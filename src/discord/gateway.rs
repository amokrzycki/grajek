use serenity::{
    all::{
        ChannelId, ConnectionStage, Context, EventHandler, GuildId, Ready, ResumedEvent,
        ShardStageUpdateEvent, UserId, VoiceState,
    },
    async_trait,
};
use tokio::sync::watch;

use super::health::{Health, sort_servers};
use crate::discord::setup::{Server, Status};

pub(super) struct GatewayEvents {
    pub(super) epoch: u64,
    pub(super) ready: watch::Sender<bool>,
    pub(super) health: watch::Sender<Health>,
    pub(super) user: UserId,
    pub(super) probe: std::sync::Mutex<Probe>,
}

/// Spike S4 only: who sits in which voice channel, per guild, as the gateway reports it.
#[derive(Default)]
pub(super) struct Probe {
    channels:
        std::collections::HashMap<GuildId, std::collections::HashMap<UserId, (ChannelId, bool)>>,
}

impl GatewayEvents {
    fn report(&self, event: &str, guild: GuildId) {
        let health = self.health.borrow();
        let Some(destination) = &health.setup.destination else {
            tracing::info!(target: "listeners", event, "no destination selected");
            return;
        };
        if destination.guild != guild {
            return;
        }
        let probe = self.probe.lock().expect("probe lock");
        let members = probe.channels.get(&guild);
        let in_channel = members
            .into_iter()
            .flatten()
            .filter(|(_, (channel, _))| *channel == destination.channel);
        let (mut humans, mut bots, mut me) = (0, 0, false);
        for (user, (_, bot)) in in_channel {
            if *user == self.user {
                me = true;
            } else if *bot {
                bots += 1;
            } else {
                humans += 1;
            }
        }
        tracing::info!(
            target: "listeners",
            event,
            channel = %destination.channel,
            listeners = humans,
            other_bots = bots,
            grajek_in_channel = me,
            guild_voice_states = members.map_or(0, |m| m.len()),
        );
    }
}

#[async_trait]
impl EventHandler for GatewayEvents {
    async fn ready(&self, _: Context, ready: Ready) {
        self.health.send_modify(|health| {
            if health.session_epoch != self.epoch {
                return;
            }
            health.reconcile_guilds(&ready.guilds);
            health.gateway = true;
            health.gateway_error = None;
        });
        self.ready.send_replace(true);
        tracing::info!("Discord gateway ready");
    }

    async fn guild_create(&self, _: Context, guild: serenity::all::Guild, _: Option<bool>) {
        {
            let mut probe = self.probe.lock().expect("probe lock");
            let seeded = guild
                .voice_states
                .values()
                .filter_map(|state| {
                    let bot = state.member.as_ref().is_some_and(|member| member.user.bot);
                    state
                        .channel_id
                        .map(|channel| (state.user_id, (channel, bot)))
                })
                .collect();
            probe.channels.insert(guild.id, seeded);
        }
        self.report("seed from GUILD_CREATE", guild.id);
        self.health.send_modify(|health| {
            if health.session_epoch != self.epoch {
                return;
            }
            health.guild_available(Server {
                id: guild.id,
                name: guild.name,
                available: true,
            });
        });
    }

    async fn guild_update(
        &self,
        _: Context,
        _: Option<serenity::all::Guild>,
        guild: serenity::all::PartialGuild,
    ) {
        self.health.send_modify(|health| {
            if health.session_epoch != self.epoch {
                return;
            }
            health.discovery_epoch = health.discovery_epoch.wrapping_add(1);
            if let Some(server) = health
                .setup
                .servers
                .iter_mut()
                .find(|server| server.id == guild.id)
            {
                server.name.clone_from(&guild.name);
            }
            if let Some(destination) = health
                .setup
                .destination
                .as_mut()
                .filter(|destination| destination.guild == guild.id)
            {
                destination.guild_name = guild.name;
            }
            sort_servers(&mut health.setup.servers);
        });
    }

    async fn channel_update(
        &self,
        _: Context,
        _: Option<serenity::all::GuildChannel>,
        channel: serenity::all::GuildChannel,
    ) {
        self.health.send_modify(|health| {
            if health.session_epoch != self.epoch {
                return;
            }
            health.discovery_epoch = health.discovery_epoch.wrapping_add(1);
            if health.setup.browsing == Some(channel.guild_id) {
                health.setup.channels.clear();
            }
            if let Some(destination) = health
                .setup
                .destination
                .as_mut()
                .filter(|destination| destination.channel == channel.id)
            {
                destination.channel_name = channel.name;
            }
        });
    }

    async fn guild_delete(
        &self,
        _: Context,
        guild: serenity::all::UnavailableGuild,
        _: Option<serenity::all::Guild>,
    ) {
        self.health.send_modify(|health| {
            if health.session_epoch != self.epoch {
                return;
            }
            health.guild_lost(guild.id, guild.unavailable);
        });
    }

    async fn channel_delete(
        &self,
        _: Context,
        channel: serenity::all::GuildChannel,
        _: Option<Vec<serenity::all::Message>>,
    ) {
        self.health.send_modify(|health| {
            if health.session_epoch != self.epoch {
                return;
            }
            health.discovery_epoch = health.discovery_epoch.wrapping_add(1);
            health.setup.channels.retain(|entry| entry.id != channel.id);
            if health
                .setup
                .destination
                .as_ref()
                .is_some_and(|destination| destination.channel == channel.id)
            {
                health.setup.destination = None;
                health.setup.status = Status::NeedsDestination;
                health.voice_error =
                    Some("Selected voice channel was removed. Choose another in Settings.".into());
                health.voice_requested = false;
                health.voice_retry = false;
                health.voice_epoch = health.voice_epoch.wrapping_add(1);
            }
        });
    }

    async fn shard_stage_update(&self, _: Context, event: ShardStageUpdateEvent) {
        let connected = event.new == ConnectionStage::Connected;
        self.health.send_modify(|health| {
            if health.session_epoch != self.epoch {
                return;
            }
            health.gateway = connected;
            health.gateway_error = if connected {
                None
            } else {
                Some("Discord gateway reconnecting. Check the network.".into())
            };
        });
    }

    async fn resume(&self, _: Context, _: ResumedEvent) {
        tracing::info!(target: "listeners", "gateway RESUMED; missed events replay next");
        let guilds: Vec<GuildId> = self
            .probe
            .lock()
            .expect("probe lock")
            .channels
            .keys()
            .copied()
            .collect();
        for guild in guilds {
            self.report("after resume", guild);
        }
    }

    async fn voice_state_update(&self, _: Context, old: Option<VoiceState>, new: VoiceState) {
        if let Some(guild) = new.guild_id {
            let event = {
                let mut probe = self.probe.lock().expect("probe lock");
                let members = probe.channels.entry(guild).or_default();
                let before = members.get(&new.user_id).map(|(channel, _)| *channel);
                let bot = new.member.as_ref().is_some_and(|member| member.user.bot);
                match new.channel_id {
                    Some(channel) => members.insert(new.user_id, (channel, bot)),
                    None => members.remove(&new.user_id),
                };
                match (before, new.channel_id) {
                    (None, Some(_)) => "join",
                    (Some(_), None) => "leave",
                    (Some(a), Some(b)) if a != b => "move",
                    _ => "state change (mute, deafen or stream)",
                }
            };
            let _ = old;
            tracing::info!(target: "listeners", event, user = %new.user_id, "voice state");
            self.report(event, guild);
        }
        if new.user_id == self.user {
            self.health.send_if_modified(|health| {
                if health.session_epoch != self.epoch {
                    return false;
                }
                let Some(destination) = &health.setup.destination else {
                    return false;
                };
                if new.guild_id != Some(destination.guild) {
                    return false;
                }
                health.voice_state(&new.session_id, new.channel_id == Some(destination.channel))
            });
        }
    }
}
