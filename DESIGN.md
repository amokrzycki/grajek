---
name: Grajek 2.0 — design reference
description: The native design reference for the Grajek 2.0 player.
colors:
  canvas: "#141612"
  card: "#1E211B"
  raised: "#282C24"
  group: "#1A1C17"
  edge: "#3A3F34"
  hover: "#31362C"
  pressed: "#3C4235"
  text: "#F2F0E8"
  text-secondary: "#B6B7AB"
  tertiary: "#8F9184"
  detail: "#B0B2A5"
  control-border: "#7A8070"
  separator: "#262A22"
  brass: "#E4C78D"
  brass-hover: "#EFD6A6"
  brass-pressed: "#C9AB70"
  brass-ink: "#1E231A"
  brass-wash-alpha: 0.16
  healthy: "#A9C79A"
  danger: "#F0AA9A"
  danger-surface: "#3A2420"
  danger-fill: "#592F2A"
  danger-hover: "#743C32"
  danger-pressed: "#482721"
  slider-track: "#3C4235"
  scroll-thumb: "#4A5042"
typography:
  display:
    fontSize: "22px"
    lineHeight: "27px"
    fontWeight: 600
  display-compact:
    fontSize: "20px"
    lineHeight: "25px"
    fontWeight: 600
  app-title:
    fontSize: "17px"
    lineHeight: "22px"
    fontWeight: 600
  headline:
    fontSize: "15px"
    lineHeight: "20px"
    fontWeight: 600
  body:
    fontSize: "14px"
    lineHeight: "20px"
  body-emphasis:
    fontSize: "14px"
    lineHeight: "20px"
    fontWeight: 500
  callout:
    fontSize: "13px"
    lineHeight: "18px"
  footnote:
    fontSize: "12px"
    lineHeight: "16px"
  measurement:
    fontSize: "12px"
    fontFeatures: tnum
  volume-measurement:
    fontSize: "14px"
    fontFeatures: tnum
fonts:
  text-family:
    windows: [Segoe UI Variable Text, Segoe UI, Arial]
    linux: [Inter, Noto Sans, DejaVu Sans]
  display-family:
    windows: [Segoe UI Variable Display]
    linux: [Inter Display]
  display-family-fallback: text-family
rounded:
  xs: "6px"
  control: "8px"
  large: "12px"
  stage: "14px"
spacing:
  tight: "4px"
  group: "8px"
  detail: "12px"
  section: "16px"
  loose: "20px"
  wide: "24px"
  window-inset: "16px"
motion:
  stage-spring: "critically damped, 0.35 s response, damping 1.0; the rise, the closing gap and the arrival colours"
  swap-spring: "critically damped, 0.25 s response, damping 1.0; the play/pause icon, the Save heart and the status capsule entrance"
  view-spring: "critically damped, 0.30 s response, damping 1.0; menu enters, the tab pill, the settings/player slide and the route menu's dim travel"
  crossfade: "150 ms; the listener crossfade, the reduced-motion title crossfade and the reduced-motion view, menu and dim fades"
  callout-fade: "150 ms; error, notice and status fades"
  reveal: "180 ms; the settings height reveals"
  mark-wash: "240 ms; the queue accent wash"
  reduced-motion: "movement never runs; the listed fades are the only variants, and a resting window requests no frame"
components:
  button-primary:
    backgroundColor: "{colors.brass}"
    textColor: "{colors.brass-ink}"
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    padding: "0px 10px"
    height: "32px"
  button-primary-hover:
    backgroundColor: "{colors.brass-hover}"
  button-primary-active:
    backgroundColor: "{colors.brass-pressed}"
  button-neutral:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    padding: "0px 10px"
    height: "32px"
  button-neutral-hover:
    backgroundColor: "{colors.hover}"
  button-neutral-active:
    backgroundColor: "{colors.pressed}"
  button-ghost:
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    height: "32px"
  button-danger:
    backgroundColor: "{colors.danger-fill}"
    textColor: "{colors.danger}"
    rounded: "{rounded.control}"
    height: "20px"
  link-composer-frame:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.full}"
    height: "36px"
  link-composer-play:
    visualCircle: "26px"
    hitArea: "32px"
    backgroundColor: "{colors.brass} while the action is Play now, otherwise {colors.raised}"
    textColor: "{colors.brass-ink}"
    typography: "{typography.body}"
    rounded: "full"
    height: "32px"
  section-tabs:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.text-secondary}"
    height: "28px"
  list-row:
    typography: "{typography.body}"
    textColor: "{colors.text}"
    rounded: "{rounded.control}"
    padding: "0px 8px"
    height: "44px"
  error-callout:
    backgroundColor: "{colors.danger-surface}"
    textColor: "{colors.danger}"
    typography: "{typography.footnote}"
    rounded: "{rounded.control}"
    padding: "4px 8px"
  notice:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text}"
    typography: "{typography.footnote}"
    rounded: "{rounded.control}"
    padding: "4px 8px"
---

# Grajek 2.0 design reference

This is the visual and interaction contract for the native Linux and Windows player built with Rust and GPUI Kit 0.7.3. Frontmatter tokens are normative; `src/style.rs` supplies the runtime palette, theme and spacing. Per-control geometry and type also live in the player source. Controller snapshots own all behavior. Extend the existing native components; never add a web renderer or a second component system.

## North star

From a second monitor you know in a second what is playing, where, and what comes next.

## Principles

1. **The track on stage.** The current track is the hero: a stage card with the dominant title, its channel, the confirmed phase and the transport. Everything else is subordinate.
2. **State visible without reading.** Color is never the only carrier. The phase has a word, repeat has words, errors have text and an icon, and the playing dot pulses only while the position advances.
3. **Controls next to what they affect.** The route picker sits on the stage, the Save heart on the route row, transport under the title, insertion actions in the composer's row, row operations behind the row's More button.
4. **Layers by tone, depth used sparingly.** Flat graphite surfaces, quiet separators and control borders separate content. Only popovers and the route menu carry shadows.
5. **Confirmation after the fact.** The controller snapshot is the only truth. No optimistic state, invented positions, fabricated waveforms or loading percentages; every confirmation and its animation starts only after the snapshot that confirms it.

## Colors

The palette is warm graphite with one brass accent. Frontmatter colors are the opaque sRGB values from `src/style.rs`; preserve semantic roles rather than choosing new colors per component.

### Primary

- **Brass**: the one accent. Filled primary actions, the playing state, selected tab text, focus lines, the caret, slider thumbs and the Save heart's fill.
- **Brass hover / pressed**: native primary pointer states.
- **Brass ink**: dark text on filled brass controls.

### Semantic

- **Healthy**: the small Discord connection dot; healthy connection text stays muted.
- **Danger**: failed connection, error state and error text.
- **Danger fill / hover / pressed**: error-callout backing and native destructive-button states. Stop stays ghost because stopping playback is reversible.

### Neutral

- **Canvas**: root window, lists, tabs and scrollbar backing.
- **Card / raised**: the stage card, inputs, neutral controls and native popovers.
- **Group**: the grouped list container.
- **Hover / pressed**: neutral interaction, row hover and native selection fill.
- **Text / muted**: primary content versus connection text, counts, measured time, empty guidance and placeholders.
- **Tertiary**: placeholder, hint and the Paused state dot and slider fill. Only on window, group, card and danger surfaces; below 4.5:1 on raised, hover and pressed.
- **Detail**: quiet metadata on hover and raised surfaces: queue ordinals, the Next row's timing line, tab counts, row durations and selected search durations.
- **Control border**: neutral-button/input boundaries, the slider bar and the scrollbar thumb.
- **Separator**: quiet structural rules, never the only actionable-control boundary.

**The One Primary Rule.** The player shows at most one filled brass action: the stage transport's play/pause while Playing or Paused, Play now in the composer otherwise, Repair or Download on the components surface. Add to queue, Queue next, Next, Stop and disclosure triggers keep their neutral or ghost treatment. State, focus and selection may use brass without becoming competing filled actions.

### State and contrast contract

Text pairs reach at least 4.5:1 and non-text boundaries at least 3:1; `src/style.rs` proves both with computed WCAG ratios. Color accompanies explicit words or a symbol. Disabled availability stays controller-owned and uses kit subdued, noninteractive states. Preserve a visible focus boundary or kit inner focus line on every interactive control; informational state symbols have no focus treatment.

### Theme strategy

Dark is the default. `style::init` calls `Theme::change(ThemeMode::Dark, None, cx)` then `Theme::update(cx, ...)`; update palette, font size, radii and shadow policy through this synchronized API. Mutating `Theme::global_mut` alone can leave component tokens or the Base scrollbar theme out of sync. Light mode and a theme toggle are not implemented or verified.

## Typography

**Text family:** Linux chooses once at startup from installed `Inter`, then `Noto Sans`, then `DejaVu Sans`. Windows prefers installed `Segoe UI Variable Text`, then `Segoe UI`, then `Arial`. Otherwise retain the kit-resolved system family. These are native candidates, not a CSS stack; do not download fonts. Frontmatter omits a fixed family because resolution depends on the machine.

**Display family:** `Inter Display` on Linux, `Segoe UI Variable Display` on Windows, falling back to the text family; used by the stage title and the app name.

**Measurement family:** preserve `theme.mono_font_family` and its installed-family resolution. Mono is reserved for measured time, volume percentage and queue positions, never ordinary control labels.

### Hierarchy

- **Display**: the stage title and the ready-card headline, 22/27 semibold (20/25 compact), at most two lines.
- **App title / headline**: "Grajek" in the header and settings (17/22, weight 600); section headings and menu titles (15/20, weight 600).
- **Body**: row titles, empty guidance and default controls, 14/20.
- **Footnote**: connection, phase, counts, errors and notices, 12/16.
- **Measurement**: tabular figures for elapsed, remaining, durations, counts, ordinals and the volume percentage.

Kit sizing uses a 16px rem, independently of the player's 14px body role.

**The Measured Data Rule.** Align changing digits with tabular figures. Keep row titles on one line with an ellipsis and the full text in the tooltip and accessible name; never shrink body titles below their established size to solve density.

## Layout

The root is a vertical flex composition with a true 16px inset and hidden outer overflow. Default window 520×660, minimum 420×620; at or below 620px height the player drops to its compact scale (region gaps 8/12/8 instead of 12/16/12). Larger windows reveal more list rows rather than enlarging controls. `style::space` names the shared 4/8/12/16 values; kit utilities use the same 16px rem.

The player orders: the 24px header; the notice; the listening region (stage card, ready card or setup card) when one exists; the composer; the collections with their list; the audio footer. Input and transport stay fixed while lists scroll; the stage card reserves every slot, so a phase change never moves the composer or the collections.

Established geometry:

- The composer field is a 36px pill (padding left 12, right 5) with a 16px leading icon in tertiary and a 26px trailing button whose hit area extends to 32px: Play on accent while nothing plays, Plus on raised while Playing or Paused, Search on raised for a query. The placeholder reads "Add a link or search YouTube" ("Add a link or search" at 420px); the kit repaints the placeholder in its theme's muted foreground on every render, so a resize must re-send the width's text.
- The composer's row is always reserved at 32px, 8px under the field and 14px above the collections. Capsules are 28px, full radius, raised, 13px text; the status capsule is 28px on the card colour. At 420px the capsules yield to ellipsis before they ever leave the row.
- Shared rows are 44px; the queue's first row is 52px (50 compact). A visible 24px More trigger exposes row operations; History and Favorites rows carry a 24px leading action. Queue positions reserve 28px; durations reserve 40px.
- The audio footer is a 28px row: the Playback menu trigger and a 200px volume group (160px at 420px) with a speaker icon, the kit slider and the percent in a 36px slot.
- The Playback menu is 300px and scrolls at 392px; row menus and the History actions menu are 220px; the route menu is 300px.

Lists use flexible height, zero minimum height and native vertical scrollbars with a reserved 16px gutter. Preserve two complete 44px rows in the stressed minimum-size layout, including error and import feedback. Windows keeps the native titlebar, DPI-aware window/input APIs, the palette and installed platform typography; native Windows interaction and mixed-DPI behavior require runtime verification.

## Elevation and depth

No decorative surface shadows: `theme.shadow = false`. Depth comes from tones, fine separators, control borders and native interaction states. Popovers and the route menu use the established popover tone plus the shadow pair (`shadow_drop` 0.5, `shadow_edge` 0.3). The kit's `theme.focus_ring = false` selects its single-line focus rendering: bordered controls tint their boundary, filled buttons draw a contrasting inset line, ghost buttons draw an edge line. Keyboard focus stays visible without an outer halo.

**The Flat Surface Rule.** Separate content through alignment, tone and a quiet rule. Do not add raised cards, glass, gradients or glow to manufacture hierarchy.

## Shapes

Use the control radius (8px) for rows, inputs, callouts and native controls; 6px for list rows, menu items and tabs; 12px for the grouped list, popovers and settings groups; 14px for the stage card. Slider thumbs and the small connection dot stay round. Filled primary and ghost buttons retain native borderless geometry.

The playback-state dot has no background, border, button geometry, hover behavior or focus target. Volume and seek wrappers reserve a transparent border at rest and switch to brass for keyboard focus without shifting layout.

## Components

### Header

A 24px row: "Grajek" in the title style (17/22, 600, display family) on the left, a 28px settings icon button on the right (ArrowLeft with "Back to player" semantics while Settings is open). While a stage card is on screen the header carries no route controls: the route pill lives in the card's route row. With no card (idle with an empty queue, or Discord unavailable) the header's middle holds the route pill and its capsule. The settings button's visual order is right-to-left of the tab order; tabbing starts at it.

### Stage card

Muted surface, 14px radius, 16px padding (12 compact), no border or shadow. Every slot is reserved, so a phase change never moves the composer: a 24px route row holding the route pill, its capsule and, at the right end, the Save heart; the display-family title on at most two lines at 22/27 (20/25 compact) with the full title in its tooltip and accessible name; a channel line that keeps a reserved 18px slot and stays empty when the channel is unknown; a 26px seek row holding the kit slider only with a confirmed nonzero duration; a 13/18 tabular times row (elapsed left, state mark and word centered, remaining as −2:21 right; elapsed and remaining count minutes without a leading zero; live and unknown durations show the elapsed time only, with no slider); and the transport row centered with a 20px gap. The playback error callout stays below the card, outside it, and is not slot-reserved.

`StagePhase` maps the controller snapshot; the card never shows anything the snapshot has not confirmed, and an accepted Play or Next does not invent a phase — only the transport's Stop follows the accepted request. The card appears once the controller reports Initializing. Initializing shows "Starting Grajek…" and an ellipsis mark with "Starting…". Connecting shows the known title else "Joining voice…" with "Joining {channel}…"; Resolving shows the known title else "Preparing your track…" with "Preparing…"; both keep only Stop enabled. Playing shows the title in text colour with the pulsing brass dot and "Playing" in accent; Paused dims the title to secondary, greys the slider (fill tertiary, thumb secondary) and offers Resume; Stopping and Disconnecting show the known title in secondary ("Stopping playback…" and "Leaving voice…" once the title is gone) with "Stopping…" and "Leaving voice…" as the state word, the channel line kept while known, and the transport disabled; Error keeps the last confirmed title (or "Playback stopped") with a danger alert mark. A visible track lacking a title uses "Untitled track". Seek gestures occupy the word slot with "Seeking…" while the elapsed label carries the preview time.

### Ready card and first run

An idle pending queue shows the ready card: "Ready to play" (footnote, tertiary), "{n} tracks in Up next" (display style), "Starts with {first title}" (callout, secondary) and a primary Play queue action. It reserves the same title, channel, seek, times and action slots as the stage card. Idle with an empty queue shows no card at all.

With no bot or no destination, the player area shows a stage-matching card (card background, radius 14, padding 16, compact 12): the footnote "Set up" in tertiary, the display text "Connect your Discord bot" or "Choose where to play", one sentence in text secondary ("Grajek plays music through your own Discord bot. Paste its token to connect.", or "Pick the Discord server and voice channel where Grajek plays."), and the primary button "Connect a bot" or "Choose destination".

### Transport and seek

Stop, play/pause and Next as round kit buttons in a centered row with a 20px gap: the accent play/pause at 52px (44 compact) with a 22px (20 compact) icon in on-accent, Stop and Next on the raised colour at 36px (32 compact) with 16px icons. The play/pause is the one accent button on the player; the composer's Play now is quiet while a card is on stage. Accessible names and tooltips are sentences: "Pause", "Resume", "Stop playback and keep the queue", "Skip to the next queued track. Repeat is bypassed."; a disabled button explains why in its tooltip. Stop stays available while an accepted Play or Next waits for its snapshot, and losing a focused enabled control returns focus to the link field.

The slider is full width. While dragging, the elapsed label shows the preview time and the state word becomes "Seeking…"; release sends exactly one seek and the label returns to the confirmed position until the snapshot answers. The slider width never changes between states; the keyboard keeps Left/Right ±5s, Page Up/Down ±10s, Home and End. No duration means no slider. A track with a confirmed duration that cannot be seeked keeps its slider visible but disabled, with the tooltip "This stream can't be seeked."

### Playing indicator

An 8px dot before the state word, decorative and hidden from accessibility; the word carries the state in a Status role. `PulseState` in `src/app/motion/pulse.rs` maps the truth: Advancing while snapshots show the position increasing — opacity 1 to 0.45 to 1 and size 8 to 6 to 8px, one cycle per second, eased in and out, driven by the window clock; Stalled once two seconds pass without a position increase; snapshots that carry no new reading (queue, volume, search or favorites updates) are not reads, the current cycle finishes and then the dot rests, and a recovering read keeps the cycle it was in; Static when paused, in transitional phases or under reduced motion (a still accent dot). Frames are requested only while the dot pulses.

### Route pill, route menu and Save heart

The voice channel is where the sound plays, so the destination is a route picker. The pill is a 24px raised capsule with a 14px speaker icon, footnote text ellipsized from 160px and a 14px chevron that points up while the menu is open. `RouteState` follows the snapshot alone: Connected names the channel with the healthy icon and, while the snapshot confirms a count, a capsule with a 13px users icon and the count in tabular figures, accessible name "{n} listening"; Voice idle names the channel with a "Voice idle" capsule; Joining shows "Joining {channel}…"; Leaving shows "Leaving voice…"; reaching Discord shows "Connecting to Discord…"; Discord unavailable shows "Discord unavailable" in danger; No destination shows "Choose a voice channel"; No bot shows "Set up your bot" and its click opens Settings instead of the menu. The accessible name is "Playback destination: {channel} on {server}. Change destination", with ", {n} listening" inserted before the period while the count is known, or the state's own honest sentence.

The menu is a 300px kit Popover anchored under the pill on the raised surface with radius 12, a 1px `edge()` top border and the popover shadow: footnote "Playing in", the channel in headline style, the server in footnote secondary, the factual connection line in a Status role ("Voice connected, {n} listening" while the count is known), the Server and Voice channel Selects shared with Settings, a separator in `edge()`, then Leave voice (logout icon) and Discord settings. A channel change while playback runs routes the existing "Stop playback and switch?" confirmation. While the menu is open the stage card below the route row and the composer dim to 0.55 opacity. Enter or Space opens the menu, a keyboard open focuses the first control, Escape closes it and returns focus to the pill; closing stays instant, because the kit popover cannot stay mounted through its own close (the S3 spike verdict).

The Save heart is a 24px icon button at the route row's right end: an 18px outline heart in text secondary, filled with the accent once the snapshot confirms the track is saved. Accessible names "Save to Favorites" / "Remove from Favorites"; the tooltip names the track. A confirmed save also shows the small "Saved" label beside the heart, in a Status role, never concealing the Remove action.

### Composer and bounded search

One 36px pill field holds the native editor and one trailing button; the fixed 32px row underneath shows the labelled capsules, a status capsule, or the search row. Nothing in the row ever moves the list below it. The field frame is the sole owner of its 1px boundary; the embedded `Input` uses `bordered(false)`. The frame has no permanent border: none at rest, control border on hover, text secondary on pointer focus, accent on keyboard focus, with the caret in accent.

The trailing button follows the phase: "Play now" while nothing plays, "Add to queue" while audio is live, "Search YouTube" for a query. The row's capsules: for a video link "Play now", "Add to queue", "Queue next", "Import playlist" (Cancel import while it runs); for a query a single "Search YouTube". The video-in-a-playlist recognition line reads "Video in a playlist. Play and queue actions use this video only." and yields to ellipsis first.

Search temporarily replaces the collection navigation with a 28px header ("{n} results" on the left, a Back text button on the right) and up to five 52px two-line result rows in the grouped container. The selected result's actions are capsules in the fixed row: "Play now", "Add to queue", "Queue next" and "Save" or "Remove"; before a selection the row reads "Choose a result to play or queue it." in tertiary. Loading shows a "Searching YouTube…" capsule, no results read "No results. Try other words.", errors show the danger capsule, and missing components add an "Open components" capsule. No result is selected automatically; selection alone has no effect. Play now replaces playback and keeps the queue; Add to queue and Queue next follow controller acknowledgement and current capacity, never interrupt playback, and close the search session with focus returned to the input. A selected result joins Favorites only through an explicit Save.

Search rules: the query hint reads "Search, then select a result to add or queue next.", Ctrl+Enter explains that a result must first be selected, submission normalizes whitespace and rejects control characters and queries over 200 Unicode scalar values without truncating, and typing or paste never submits. Result rows carry the accessible name "{title}, {channel}, {duration}". Failed actions keep the results for a retry. The controller owns monotonically identified transient sessions and one cancellable metadata process; editing the input, Cancel, Back, Escape, Ctrl+1/2/3, Settings and the components surface retire search while the input text remains, and completion never steals focus. Escape respects open popovers and tooltips first. Tab reaches the results and their actions; Up/Down/Home/End reveal entries and Enter or Space only selects. Queue next help reads "Queue next: {title}. Plays after the current track; does not interrupt it." Hide and show keep the same window and session, and quitting joins the cancellation cleanup.

The status capsule appears only after the snapshot that confirms or refuses an action. Confirmed insertions read "Added as #N" followed by the title in text secondary; Queued next and Moved to next keep their leads, and the Repeat Track note — "Repeat Track is on. Press Next to play it." — lives in the tooltip and accessible name. Import feedback shares the row as a status capsule; import never starts or interrupts playback, and no fabricated progress percentages exist.

### Collections, rows, menus and footer

**Segmented tabs.** Collection navigation is one TabList row of three equal-width 28px segments (radius 6, padding 10, 8px gaps) labelled Up next, History and Favorites, with the live count beside each label in 12/16 tertiary tabular numerals. Counts hide at zero and read Full at capacity (queue 100, favorites 500). The active segment carries a muted background pill 8px below the composer; the pill slides between segments on a critically damped 0.3s spring, and reduced motion snaps it. Segments are plain focusable divs: Left, Right, Home and End move between segments and activate them, Tab passes through to the rows, and mouse down focuses the segment before selecting it. Ctrl+1/2/3 switches collections from anywhere; count-only snapshot changes never navigate. In History the row keeps a 24px "…" ghost button at its right end.

**History actions menu.** The "…" button opens a 220px layer-2 popover anchored top right: the single item "Clear history" (disabled without a controller or an empty History). Activating it swaps the content to the confirmation: "Clear all N videos from History?", a danger "Clear history" button and a "Cancel" item. Cancel returns to the action list and steps focus back onto Clear history; the confirm sends the existing Clear History command, closes every popup and focuses the composer. Leaving the section or emptying the History closes the menu and forgets the question.

**Grouped rows.** Each collection scrolls inside one group container (`style::group()` background, radius 12, vertical padding 2, 8px below the tabs) that reserves a 16px right gutter for the scrollbar. Rows are 44px tall (10px horizontal padding, 2px row inset, radius 6, 10px gaps) with a 1px inset separator starting 50px from the row's left edge. Row states: transparent at rest, list_hover on hover, list hover plus a 1px inner accent line for keyboard focus (stronger than hover), the wash for pending changes, and the hover background while the row menu is open. Queue rows carry a 28px ordinal, the title and a 24px More button; History rows carry the 24px Replay action, the title, the duration slot and a 24px More button; Favorites rows carry the 24px Play action, the title, the duration slot and a 24px More button. The duration slot stays reserved when the duration is unknown. A saved queue row shows a 12px accent heart (Status role "Saved to Favorites"), and History rows no longer label saved tracks.

Row actions: Queue More exposes Move to next, Move up, Move down, Save to Favorites or Remove from Favorites, and Remove from queue; History More exposes Add to queue, Queue next, Save or Remove, and Forget from History; Favorites More exposes Add to queue, Queue next and Remove from Favorites. Alt+Up/Down and Delete remain direct queue row shortcuts; Tab/Shift+Tab traverse rows, Up/Down and Home/End reveal logical rows, and arrows or Tab navigate enabled popover buttons. Focus follows stable IDs in the queue and canonical URLs in History and Favorites; snapshot removal reconciles open menu targets and restores focus to the trigger, a surviving neighbour or the input.

**Next row.** The queue's first row is a 52px continuation of the stage (50px compact): the footnote "Next" in accent, the title at body emphasis (weight 500), and a second line naming when it plays. The line comes from the snapshot alone: "in M:SS" while playing with a known duration and Repeat Track off, "after the current track" when paused or the duration is unknown, "after you press Next" under Repeat Track, "Loading title…" while the controller resolves the title, "Title unavailable" when the lookup fails. The Next row carries no saved heart; its actions sit behind the same More button as the other queue rows.

**Empty states.** One calm sentence inside the group: "Nothing up next. Paste a link above.", "Nothing played yet. Videos appear here once they start playing." and "Keep discoveries here. Save a track from playback, Up next, History or search results." Loading title… and Title unavailable stay factual and playable according to controller gates. No decorative icons, no centered hero, no restatement of the composer.

**Menus.** Every popover shares the layer-2 look: the popover background, radius 12, a 1px `edge()` top border, 6px padding and the shadow pair. Menu items are 28px ghost rows with radius 6 and 0.4 opacity when disabled. The panel surface itself appears at once; only its content enters, sliding 4px down and fading on the critically damped 0.3s popover spring. Kit Selects keep their own enter, a menu's first render records the view without animating it, a panel opened taller adopts its full height, and search results and the components surface do not fade. Menus mount only while open so state replays per open. The Playback menu names its trigger in words ("Repeat off", "Repeat track", "Repeat queue") beside a 14px repeat icon that turns accent while active, so repeat never needs colour alone; inside, the Repeat footnote, three radio items whose selected one carries the check icon, the "Remember queue" and "Continue on error" switches, and "Clear queue" ("Keeps the current track and cancels playlist imports.", disabled until the controller is ready and whenever queue and import are both absent). Repeat preserves the saved controller semantics: only a track that finishes naturally repeats, and Next and Stop never repeat. Queue row menus disable Move to next and Move up on the first row and Move down on the last, where they would be no-ops. Escape closes a popover and returns focus to its trigger; section changes, opening Settings and losing gateway availability close menus.

**Queue options and navigation.** The Playback menu keeps queue preferences reachable from History and Favorites too, with no second queue-preferences toolbar. Remember queue and Continue on error render saved preferences without optimistic state; the repeat row cycles Off, Repeat Track and Repeat Queue. Clear queue removes pending entries and cancels an active import while preserving the current track, and keeps its access from any collection. Section changes close the queue options menu; opening Settings or losing the gateway closes both menus, and gateway loss also recovers input focus. Ctrl+1/Ctrl+2/Ctrl+3 switches Up next, History and Favorites; the pending count appears once in Up next, with Full at capacity.

**Footer.** The audio footer is a 28px row 10px under the list, with no border. It carries the Playback menu trigger and the volume group: a speaker icon (muted at 0%), the kit slider, and the percent in a 36px slot in primary tabular numerals. The group is 200px wide, 160px at the 420px window width; its accessible label stays "Bot volume, N%". It controls the bot stream, not system volume; keyboard arrows, Page keys, Home/End, coalescing, commit and controller rollback are unchanged.

### Favorites

Favorites is a local, newest-first collection of deliberately saved videos capped at 500 unique entries. Save and Remove change membership only: they never join voice, prepare or start audio, reorder the queue, change repeat or record History; Play now remains the explicit action that replaces playback. Membership renders only after controller confirmation. Canonical video URL identity means different supported URL forms for one video produce one favorite; repeated Save keeps the entry and its position. Capacity refuses with "Favorites full (500 tracks). Remove a favorite and try again."; nothing is evicted. An invalid or oversized list drops only the offending entries, after an exact backup of the original file. Favorites survives queue consumption, History eviction or clearing and restart, and never autoplays on restore.

**Membership and focus.** Save and Remove need only a running controller, not Discord availability, queue capacity or playback components. Favorite Play now, Add to queue and Queue next reuse the existing controller paths and capability checks: Add to queue stays requestable at a full queue and receives the refusal, while Queue next is disabled when full; Save and Remove stay available in either case. Membership and focus follow the canonical URL, so positions are only neighbour fallbacks: inserting or removing another favorite keeps focus on the same URL, removing the focused favorite closes its menu and focuses the surviving neighbour's More, and removing the last returns focus to the composer. Changes render only after the snapshot confirms them and never steal focus; visible actions always read Save or Remove, so a "Saved" indicator never conceals a removal.

**Metadata fill.** A later explicit Save may fill missing facts from metadata the controller already knows, in the order selected search result, then matching current playback facts, then History and queue — without overwriting known facts, reordering or starting a lookup. A favorite with no title never reads as loading, because saving performs no lookup.

### Playback and seek errors

The danger callout sits immediately below the stage card, before the composer. It displays the playback error or, when absent, the seek failure. Native Alert semantics, a maximum two-line clamp, a full-message tooltip, the danger surface and control radius. Independent import feedback must not replace this error or alter playback phase.

### Settings

The surface carries its own header: a 28px ArrowLeft icon button ("Back to player") beside "Discord settings" in the title style. Content sits 24px above each section heading (headline style) with 8px below, and each section's content sits in a group container (`style::group()` background, radius 12, padding 12):

1. **Bot**: a status dot (green when connected, danger on failure, muted otherwise), the factual status text, and "Change credentials" as a visible 28px secondary button. Token-flow failures, storage notices and environment-credential notes stay inside the Bot group. The token flow keeps a persistent "Bot token" label, the masked field, the radio choice "Save in the system keychain" or "Use for this session only", one primary "Connect a bot" button, the "How to create a bot" disclosure and the validation alert "Paste a bot token before connecting."
2. **Playback destination**: footnote labels "Server" and "Voice channel" above 32px kit Selects on the card background with radius 8, each with a 32px round Refresh icon button beside it ("Refresh servers" and "Refresh channels"). Select lists scroll at 224px. The tertiary helper "Unavailable channels show the reason in the list." is always present; option rows keep 48px minimum height with the disabled reason on its own line, and the controller-owned selected-destination Status remains while browsing another server.
3. **Preferences**: the disclosure keeps the 180ms height reveal; the group holds the kit Switch row "Keep playing when the window closes".
4. **Playback components**: 40px rows with the tool name on the left and the state on the right ("Missing", "Not checked", "Checking…", "Ready" in green, "Needs repair" in danger, other states muted); the repair reason stays under its row. "Download" or "Repair" is the only accent button on the screen (a secondary progress action while a download runs, and no action at all when both components are ready) and opens the components surface; "Check components" stays a ghost action.

**Destination confirmation.** Changing a destination while playing mounts a group on `danger_surface()`: "Stop playback and switch?" (weight 600), one consequence sentence naming both channels ("Music stops in {old}. The queue stays and you can start it in {new}." with a truthful fallback when a name is unknown), then "Stop and switch" in the danger fill (it receives focus) and "Keep playing" secondary. Escape equals Keep playing.

**Height reveals.** Credentials, Preferences and the bot guide keep the 180ms measured reveal. A panel at rest mounts bare: the kit's measured clip can under-report wrapped text inside a padded group and stay short forever, so the clip is only used mid-animation. Reduced motion mounts the panel bare without a frame.

### Playback components surface

Settings and startup share a native **Playback components** surface on Windows and Linux. Separate flat yt-dlp and Deno rows show factual Missing, Not checked, Checking, Ready or Needs repair states; a successful bounded version check, not file presence, earns Ready. The fixed heading and action region frame a scrollable diagnosis/Details area. Download/Repair is the sole filled brass action; real byte progress, cancellation, background continuation, retry and return remain available at minimum size. Details discloses versions, paths, sources, checksums, licences and full failure diagnostics. No download starts without consent; completion never starts playback. The panel restores player/settings focus on dismissal. Repairs publish under LOCALAPPDATA/Grajek/tools on Windows without touching PATH or the installer copy, and failed or cancelled downloads preserve the previous tools.

### Help

Help is application-owned using Base TooltipOverlay/TooltipRequest and its anchor-aware Positioner. A 300px maximum-width surface wraps within viewport-minus-32px dimensions. Open/close transitions cancel both visible and delayed help; help is suppressed while menus or Settings are active. Pointer ownership prevents an old trigger's leave event from hiding a newer tooltip; keyboard F1 help is not dismissed by pointer modality changes. Escape, ordinary key navigation, pointer actions and window activation changes dismiss help. Tooltips carry the full text.

## Motion

Springs are critically damped (`Spring` response with damping 1.0): no bounce anywhere, because Grajek has no momentum gestures. The clock lives on the window (`src/app/motion/`), never in element state, so a row scrolling back into view or a Settings round-trip never replays a finished animation. Frames are requested only while something moves. The menu enter and the collection pill are the two element-keyed exceptions, safe because a menu panel unmounts when it closes and the pill starts only on a tab change. GPUI cannot scale ordinary elements; only SVG icons scale.

| # | Movement | Trigger | Implementation | Reduced motion |
| --- | --- | --- | --- | --- |
| M1 | The next row's title rises into the stage card's title slot; the old title fades in the slot; the list closes the gap | snapshot: Resolving snapshot of the rotated track (controller-confirmed rotation); arrival colour settles on Playing | 0.35s spring. The rotation snapshot (front row removed while Connecting or Resolving to its URL) holds the removed Next row's space reserved and records the row bounds relative to the queue list; the first Resolving snapshot that shows the new track flies its title from those bounds (or a 12px slide when the row was never on screen or the queue list is no longer painted) into the slot in the Preparing muted colour while the slot fades any different old text, and springs the held gap closed together with the rise. The Playing snapshot starts no new flight; it only settles the arrival colour from muted to full. When the slot already shows the title, the rise is skipped and only the held gap closes. If Resolving is skipped (direct Playing), the flight slides from the slot. If the start fails after Resolving, the flight fades normally, no gap stays held and nothing replays. Plain removals, queued duplicates of the playing track and Clear queue never hold or close a gap | 150ms crossfade in the slot at Resolving when the title differs; the held gap closes without a pulse; no frames run after the fade |
| M2 | Play/pause icon scale and the title and slider colours | snapshot: Playing and Paused | icon 0.8 to 1 on the 0.25s spring; colours 200ms | instant |
| M3, M4 | Playing dot pulse and stall | position advancing or not advancing | one-second cycle, window clock | static dot |
| M5 | Route menu from the pill; stage and composer dim | open, close | 0.30s spring, 6px above its resting place; the dim to 0.55 travels with the menu on the same spring. The panel unmounts at once on close, but the dim reveals back along the spring (the kit popover cannot stay mounted through its close) | 150ms fade of the menu content and the dim, on the window clock |
| M6 | Row and Playback menu content | open | 0.30s spring, 4px down while fading | 150ms fade on the window clock |
| M7 | Status capsule | snapshot confirms an action | 0.25s spring, 4px up while fading | 150ms fade |
| M8 | Accent wash on a queue row | snapshot confirms add or move | 240ms, fading from 0.16 opacity | none |
| M9 | Save heart fill and icon scale | favorites snapshot | 0.25s spring, colour and scale | colour only |
| M10 | Active collection background slides | tab change | 0.30s kit spring on the element-keyed pill, so the state survives re-renders and only a tab change starts it | instant |
| M11 | Player and Settings slide | `settings_open` | 0.30s spring, 12px | fade |
| M12 | Settings panel height reveal | expand | 180ms measured reveal | mount without animation |
| M13 | Error callout and notice | new text | 150ms fade | none |
| M14 | Listener count | snapshot | 150ms crossfade | instant |
| M15 | Pressed state | pointer-down | immediate (kit) | same |

Never animate position ticks (time jumps once per confirmed snapshot), volume, or the first render on an already playing track. The queue mark keys on the consumed landing, never on a retained enqueue result; the row holding keyboard focus is skipped; an unanswered move request expires after 2s.

Reduced motion — the platform preference (the XDG portal on Linux, SPI on Windows) or `GRAJEK_REDUCE_MOTION` set to anything other than empty/0 — never moves anything: the springs and slides are skipped, the fades above are the only variants, and a resting window requests no frame.

## Accessibility

- **Contrast.** Every text pair at least 4.5:1 with the tertiary rule (only on window, group, card and danger surfaces) and detail on hover and raised surfaces; non-text boundaries at least 3:1. Proven by computed WCAG 2.2 ratios in `src/style.rs`.
- **State without color.** Repeat mode reads in words, playing state has its word and mark, errors carry text and an icon, and the saved heart has accessible names and state.
- **Targets.** The smallest control is 24px (row More); the field's trailing button keeps a 32px hit area around its 26px visual.
- **Tab order.** Settings, route pill, heart, seek, Stop, play/pause, Next, the field with its action, the row-action capsules, the collections (with the History actions and search Back controls), the rows (including search results), Playback, volume. With search open, Back takes the collections' place and the result rows the rows' place. Explicit tab indices place the virtualized rows before the footer, so the cycle test names every stop and fails on an unknown one; every control stays reachable by Tab, and within the list Up/Down, Home/End and Tab move between rows.
- **Names and tooltips.** Every icon-only control has an accessible name and a tooltip sentence. Focus is visible only for keyboard modality (`FocusPresentation` in `src/app/ui/focus.rs`).
- **Reduced motion.** Every movement in the table has its variant.

## Copy rules

UI copy is English, sentence case, with no exclamation marks, no "please" and no "successfully". UI copy, tooltips, accessible labels, status text and docs never use the middle dot character (U+00B7); facts are separated by layout (separate element, slot, second line, secondary color) or sentence punctuation (comma, colon, period). The ratchet test in `src/app/tests/copy.rs` owns the remaining counts.

## Evidence paths

- `src/app/tests/native_ui.rs` runs `native_player_redesign_evidence` (and the `native_search`, `native_favorites` and `queue_next` cases) at 520×660 and 420×620; `GRAJEK_CAPTURE_DIR` selects the destination and `GRAJEK_CAPTURE_WIDTH` (`520` or `420`) the size, with `GRAJEK_CAPTURE_CASES` filtering. Captures are written outside git to the chosen directory.
- `src/app/tests/native_search.rs`, `src/app/tests/native_favorites.rs` and `src/app/tests/queue_next_native.rs` add the search, favorites and queue-next cases through the same fixture.
- `scripts/capture-native-window.py` captures the real GPUI window through KDE; it requires Python D-Bus, GLib and Pillow, changes no desktop focus and is not an application runtime dependency. GPUI `render_to_image` is unsupported on Linux.

Offline captures establish only the states and local layout they show. They do not establish live Discord audio, the native Wayland backend, Windows runtime behavior, assistive-technology behavior or fractional scaling. Verification covers the full Cargo suite, strict Clippy and formatting; live compositor motion is not captured.

## Decisions — Grajek 2.0

- **D1 (tokens).** One warm graphite palette with a single brass accent; every color, spacing, radius and type value is a token in `src/style.rs` (16px kit rem, 14px body), and components never hard-code hex values. Tertiary is restricted to the surfaces where it reaches 4.5:1.
- **D2 (channel line).** The current track's YouTube channel is a snapshot fact: yt-dlp's `channel` field with `uploader` fallback, normalized like the title and absent when neither is reported. It is labelled as the channel; an artist is never derived by parsing the title.
- **D3 (stage).** The current track leads as a stage card with reserved slots; while a card is on screen the header carries no route controls, and the ready, setup and phase cards share one geometry so the composer never moves.
- **D4 (shadows).** Shadows are allowed on popovers and the route menu only. Every other surface stays flat; depth comes from tones, separators and control borders.
- **D5 (route picker).** The voice destination is a route picker: a pill on the stage's route row with a menu under it, not a settings-only concern. Its states and the listener capsule follow the snapshot alone.
- **D6 (composer).** The composer is one pill field with a single trailing action and a fixed 32px row beneath it; the row carries capsules, one status capsule or the search row, and nothing in it ever moves the list.
- **D7 (Enter while playing).** Enter and Ctrl+Enter follow the controller phase. While Playing or Paused, Enter adds to the queue and Ctrl+Enter plays now; in every other phase Enter plays now and Ctrl+Enter adds to the queue. Search queries keep Enter as Search YouTube. Tooltips and F1 help state the current phase's shortcut, written as sentences.
- **D8 (collections).** One segmented TabList switches Up next, History and Favorites; all three rows share one 44px shell inside a single group container, and the queue's first row is a stage-continuation Next row.
- **D9 (Playing dot).** The Playing dot may pulse only while the position advances; it is otherwise static and is never an audio meter.
- **D10 (listener count).** The count of humans in the destination voice channel is a snapshot fact the gateway confirms. Voice states seed it per guild; bots and Grajek itself never count. It hides while the gateway is disconnected, after a resume that cannot be confirmed, and until a destination's first complete picture. Only the count reaches the UI; never a name, ID or avatar. A user whose bot flag arrives in neither the voice state's member nor the `GUILD_CREATE` member list counts as human.
- **D11 (settings).** Settings carries its own header and grouped sections; first run explains itself from stage-matching cards in the player area, and no second wizard exists.
- **D12 (copy).** UI copy is English, sentence case, and never uses the middle dot character (U+00B7); tooltips carry the full text and accessible names are sentences.
- **D13 (window sizes).** Users have FHD or larger screens, so the window grows instead of compressing the redesign: 520×660 default, 420×620 minimum, compact type scale and spacing at or below 620px.

## Do's and Don'ts

### Do:

- **Do** preserve the palette tokens, native controls and installed platform font resolution.
- **Do** lead with the title and factual playback state, then transport and bounded volume.
- **Do** retain one filled primary, visible small header actions and quiet visible secondary actions.
- **Do** preserve the root inset, fixed controls, flexible lists and the 44px row rhythm.
- **Do** keep explicit state text, visible focus, accessible labels and full-text tooltips.
- **Do** verify both native sizes, popovers, long text, loading, errors and disabled states against the final source.

### Don't:

- **Don't** repeat the link instruction in a headline, subline, label and empty list; the composer's placeholder and icons carry it.
- **Don't** bring back a full-width brass bar, a one-item More menu, or a composer that moves relative to its state's listening block.
- **Don't** clear the link field, light a row or claim a queue insertion before a controller snapshot confirms it.
- **Don't** restore the outlined stamp, a separate volume row, inline preference controls or a redundant pending count.
- **Don't** introduce artwork, waveforms, invented playback positions, optimistic phase changes or loading percentages.
- **Don't** add a retro hardware skin, music-note ornament, streaming-service navigation or SaaS dashboard vocabulary.
- **Don't** hide essential row actions until hover or remove focus feedback for aesthetics.
- **Don't** label a membership control Saved while it performs Remove, or let Save/Remove imply playback.
- **Don't** treat selected destination context as proof of connection or offline captures as live-service/platform acceptance.
- **Don't** use the middle dot character (U+00B7) in UI copy, tooltips, accessible labels, status text or docs. Separate facts with layout or sentence punctuation.
