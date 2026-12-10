use std::collections::HashMap;

use serenity::all::{ChannelId, GuildId, Member, UserId, VoiceState};

use crate::discord::setup::{Server, Setup, Status};

#[derive(Clone)]
pub(super) struct Occupant {
    pub(super) channel: ChannelId,
    pub(super) bot: bool,
}

/// A guild's voice-channel picture: whole only right after a `GUILD_CREATE`.
#[derive(Clone)]
pub(super) enum GuildVoice {
    Unseeded,
    Seeded(HashMap<UserId, Occupant>),
}

#[derive(Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "gateway, voice, join intent and retry eligibility are independent facts"
)]
pub struct Health {
    pub discovery_epoch: u64,
    pub session_epoch: u64,
    pub setup: Setup,
    pub gateway: bool,
    pub voice: bool,
    pub gateway_error: Option<String>,
    pub voice_error: Option<String>,
    /// Only transient failures remaining after Songbird's own retries may rejoin.
    pub voice_retry: bool,
    pub voice_epoch: u64,
    pub voice_requested: bool,
    // Session IDs are compared for stale-event protection, never displayed or logged.
    pub voice_session: Option<String>,
    /// Humans in the destination channel; None until the gateway has reported the whole channel.
    pub listeners: Option<u32>,
    // Only the count ever reaches the UI; names and IDs never leave the Discord layer.
    pub(super) voice_states: HashMap<GuildId, GuildVoice>,
}

impl Health {
    pub(super) fn guild_lost(&mut self, guild: GuildId, temporary: bool) {
        self.discovery_epoch = self.discovery_epoch.wrapping_add(1);
        if temporary {
            if let Some(server) = self
                .setup
                .servers
                .iter_mut()
                .find(|server| server.id == guild)
            {
                server.available = false;
            }
        } else {
            self.setup.servers.retain(|server| server.id != guild);
        }
        if self
            .setup
            .destination
            .as_ref()
            .is_some_and(|destination| destination.guild == guild)
        {
            if temporary {
                self.setup.status = Status::Failed(
                    "Selected server is temporarily unavailable. Wait for Discord or refresh."
                        .into(),
                );
            } else {
                self.setup.destination = None;
                self.setup.status = Status::NeedsDestination;
            }
            self.voice_error = Some(
                "Selected server is unavailable. Playback stopped; retry when it is available."
                    .into(),
            );
            self.voice_requested = false;
            self.voice_retry = false;
            self.voice_epoch = self.voice_epoch.wrapping_add(1);
        }
        if temporary {
            if let Some(voice) = self.voice_states.get_mut(&guild) {
                *voice = GuildVoice::Unseeded;
            }
        } else {
            self.voice_states.remove(&guild);
        }
        self.recount();
        if self.setup.browsing == Some(guild) {
            self.setup.channels.clear();
        }
    }

    pub(crate) fn refresh_servers(&mut self, epoch: u64, mut servers: Vec<Server>) -> bool {
        if self.discovery_epoch != epoch {
            return false;
        }
        let lost = self
            .setup
            .destination
            .as_ref()
            .map(|destination| destination.guild)
            .filter(|guild| !servers.iter().any(|server| server.id == *guild));
        if let Some(guild) = lost {
            self.guild_lost(guild, false);
        }
        sort_servers(&mut servers);
        self.setup.servers = servers;
        lost.is_some()
    }

    pub(super) fn reconcile_guilds(&mut self, guilds: &[serenity::all::UnavailableGuild]) {
        self.discovery_epoch = self.discovery_epoch.wrapping_add(1);
        if let Some(guild) = self
            .setup
            .destination
            .as_ref()
            .map(|destination| destination.guild)
        {
            match guilds.iter().find(|entry| entry.id == guild) {
                None => self.guild_lost(guild, false),
                Some(entry) if entry.unavailable => self.guild_lost(guild, true),
                Some(_) => {}
            }
        }
        self.setup
            .servers
            .retain(|server| guilds.iter().any(|guild| guild.id == server.id));
        for server in &mut self.setup.servers {
            server.available = guilds
                .iter()
                .any(|guild| guild.id == server.id && !guild.unavailable);
        }
    }

    pub(super) fn guild_available(&mut self, server: Server) {
        self.discovery_epoch = self.discovery_epoch.wrapping_add(1);
        let id = server.id;
        self.setup.servers.retain(|entry| entry.id != id);
        self.setup.servers.push(server);
        if self
            .setup
            .destination
            .as_ref()
            .is_some_and(|destination| destination.guild == id)
        {
            self.setup.status = Status::Ready;
        }
        sort_servers(&mut self.setup.servers);
    }

    pub(super) fn voice_state(&mut self, session: &str, in_channel: bool) -> bool {
        if !self.voice_requested {
            return false;
        }
        if in_channel {
            if self.voice_session.is_some() {
                return false;
            }
            // The gateway identifies the session before the driver finishes connecting.
            self.voice_session = Some(session.into());
            return true;
        }
        if self.voice_session.as_deref() != Some(session) {
            return false;
        }
        self.voice = false;
        self.voice_retry = false;
        self.voice_requested = false;
        self.voice_epoch = self.voice_epoch.wrapping_add(1);
        self.voice_error = Some("Bot left or was moved from the configured voice channel. Check permissions, then press Next or Play URL.".into());
        true
    }

    /// A `GUILD_CREATE` carries every voice state of one guild, so its seed is the
    /// whole picture. It only fills an Unseeded guild: a late `GUILD_CREATE` cannot
    /// be newer than the voice events already tracked, so it never overwrites them.
    pub(super) fn seed_voice_states(
        &mut self,
        guild: GuildId,
        voice_states: &HashMap<UserId, VoiceState>,
        members: &HashMap<UserId, Member>,
    ) {
        if matches!(self.voice_states.get(&guild), Some(GuildVoice::Seeded(_))) {
            return;
        }
        let seeded = voice_states
            .values()
            .filter_map(|state| {
                let channel = state.channel_id?;
                let bot = state.member.as_ref().is_some_and(|member| member.user.bot)
                    || members
                        .get(&state.user_id)
                        .is_some_and(|member| member.user.bot);
                Some((state.user_id, Occupant { channel, bot }))
            })
            .collect();
        self.voice_states.insert(guild, GuildVoice::Seeded(seeded));
        if self.destination_is(guild) {
            self.recount();
        }
    }

    /// One voice-state event, ignored unless a `GUILD_CREATE` has seeded the guild:
    /// a single event cannot give the whole channel. Returns whether it changed the
    /// count, so the UI is never woken without a new one to show.
    pub(super) fn track_voice_state(
        &mut self,
        guild: GuildId,
        user: UserId,
        channel: Option<ChannelId>,
        bot: bool,
    ) -> bool {
        let Some(GuildVoice::Seeded(members)) = self.voice_states.get_mut(&guild) else {
            return false;
        };
        let before = members.get(&user).map(|occupant| occupant.channel);
        match channel {
            Some(channel) => {
                members.insert(user, Occupant { channel, bot });
            }
            None => {
                members.remove(&user);
            }
        }
        let touched = self.setup.destination.as_ref().is_some_and(|destination| {
            destination.guild == guild
                && (before == Some(destination.channel) || channel == Some(destination.channel))
        });
        if !touched {
            return false;
        }
        let count = self.count();
        if self.listeners == count {
            return false;
        }
        self.listeners = count;
        true
    }

    /// Voice events may have been missed, so no seed survives this.
    pub(super) fn invalidate_voice_states(&mut self) -> bool {
        for voice in self.voice_states.values_mut() {
            *voice = GuildVoice::Unseeded;
        }
        let before = self.listeners;
        self.recount();
        before != self.listeners
    }

    pub(super) fn recount(&mut self) {
        self.listeners = self.count();
    }

    fn destination_is(&self, guild: GuildId) -> bool {
        self.setup
            .destination
            .as_ref()
            .is_some_and(|destination| destination.guild == guild)
    }

    fn count(&self) -> Option<u32> {
        if !self.gateway {
            return None;
        }
        let destination = self.setup.destination.as_ref()?;
        let Some(GuildVoice::Seeded(members)) = self.voice_states.get(&destination.guild) else {
            return None;
        };
        let humans = members
            .iter()
            .filter(|&(user, occupant)| {
                *user != destination.bot && occupant.channel == destination.channel && !occupant.bot
            })
            .count();
        Some(u32::try_from(humans).unwrap_or(u32::MAX))
    }

    pub fn error(&self) -> Option<String> {
        self.gateway_error
            .clone()
            .or_else(|| self.voice_error.clone())
    }
}

pub(super) fn sort_servers(servers: &mut [Server]) {
    servers.sort_by_cached_key(|server| (server.name.to_lowercase(), server.id));
}
