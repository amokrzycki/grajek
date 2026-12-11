---
name: Grajek — Signal Ledger
description: A precise, warm native desktop controller anchored by real playback state.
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
    fontSize: "18px"
    fontWeight: 600
  title:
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
    rounded: "{rounded.control}"
    height: "40px"
  link-composer-play:
    backgroundColor: "{colors.brass}"
    textColor: "{colors.brass-ink}"
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    height: "32px"
  section-tabs:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.text-secondary}"
    height: "30px"
  playback-state-symbol:
    typography: "{typography.footnote}"
    size: "12px"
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

# Design System: Grajek — Signal Ledger

## Overview

**Creative North Star: "Signal Ledger"**

Grajek is precise, warm, quiet and independent. Premium comes from readable hierarchy, consistent geometry and native interaction quality. The dominant track title, inline playback state and measured time express the existing identity without artwork, meters or animation. The player refinement corrects native scale, spacing and component rendering within the established palette and composition.

This is the visual contract for a native Linux and Windows desktop application built with Rust and GPUI Kit 0.7.3. Frontmatter tokens are normative; `src/style.rs` supplies the runtime palette and theme. Per-control geometry and type also live in the player source. Controller snapshots own behavior; `.impeccable/surfaces/player.md` records the player composition. Extend existing native controls rather than adding a web renderer or another component system.

**Key Characteristics:**

- Warm charcoal surfaces with restrained brass emphasis.
- Prominent track type and monospaced measurements.
- Informational playback symbols paired with explicit state text.
- Flat composition grouped by proximity, with visible native affordances.
- Compact controls, quiet secondary actions and flexible lists.

### Evidence and documentation boundary

The player refinement is implemented in `src/app.rs`, `src/app/layout.rs`, `src/app/ui/stage.rs`, `src/app/{transport,queue,history,progress}` and `src/style.rs`. The Signal Ledger palette and native font preferences are preserved.

Evidence for the 2026-10-30 composition pass is `.impeccable/review/composition/{before,after}` (same fixture, 26 and 27 states at both sizes). Older native evidence comes from `native_player_redesign_evidence` in `src/app/tests/native_ui.rs`. Matching baseline and refined captures live in `.impeccable/review/refinement/{before,after}/{state}-{420,520}.png`; the suffixes mean 420×480 and 520×560. The base matrix includes idle, playing with populated/empty queue, focused/unfocused URL, paused, connecting, resolving, importing with an error, playback error, disconnected, full queue, History, Queue options, More and setup. `GRAJEK_CAPTURE_DIR` selects the destination. `GRAJEK_CAPTURE_INTERACTIONS=1` adds input/button hover, pressed button and keyboard focus on transport/queue actions. The fixture uses realistic long titles and Unicode, applies production snapshot subscriptions, and verifies the native Pause intent/acknowledgement and typing/Ctrl+Enter path. These captures replace the rejected visual conclusion of the previous review; tests alone do not establish craftsmanship.

Linux captures use the actual GPUI X11 window through KDE XWayland. `scripts/capture-native-window.py` resolves only the fixture PID/caption to its KWin UUID and uses ScreenShot2 CaptureWindow directly, validating dimensions before saving compositor pixels. This avoids the desktop-focus race in the older Spectacle active-window driver. GPUI `render_to_image` is unsupported on Linux. The capture helper requires Python D-Bus, GLib and Pillow; it changes no desktop focus and is not an application runtime dependency. Offline snapshots establish only the states and local layout they show. They do not establish live Discord audio, the native Wayland backend, Windows runtime behavior, assistive-technology behavior or fractional scaling.

Verification covers the full Cargo suite, strict Clippy, formatting, native build and the separate opt-in capture test. Regression tests cover keyboard-only disclosures, explicit playlist import, focus recovery, phase-specific headlines and real paused transport combined with a full queue, long Discord context, import feedback and errors at both supported sizes. An HTML/CSS detector does not apply to this native Rust/GPUI surface.

`.impeccable/design.json` remains stale and intentionally unchanged under the requested write boundary. Its translated HTML/CSS previews are not native implementation APIs. `PRODUCT.md` also retains older player wording and GPUI minimize-only claims; those claims are not adopted here. The local surface brief remains ignored by the existing repository rule, which is unchanged.

The previous theme used a 14px rem, making `p_4` 14px, `text_sm` 12.25px, `text_xs` 10.5px and kit medium buttons 28px despite the documented targets. The theme now uses a 16px rem and the player explicitly selects 14px body text, so utility sizes match their intended pixels.

## Product experience and native interaction contract

The 2026-10-30 experience pass supersedes the earlier player-only composition and unchanged-setup scope above; the later Main player cohesion section supersedes its idle and link-entry descriptions. Signal Ledger colors, fonts, type roles and native integration remain unchanged.

Configured settings lead with a compact factual bot status and **Playback destination**: one labeled native server Select, then one voice-channel Select. Refresh belongs beside each field. An explicit selected-destination Status remains controller-owned while browsing another server. Permission and unsupported-stage reasons stay inside the affected option; disabled names use one ellipsized line so their reason cannot collide with the next row, while the accessible name contains the full name and reason. Enabled names can wrap to two lines. Menus have a 224px maximum list height and use the kit's window-aware flip/clamp. Credential editing and Preferences are disclosures. Settings has an explicit scroll handle, scrollbar gutter, and focus-revealing wrappers for offscreen controls. Changing a live destination still invokes the controller's Stop-and-switch confirmation, with explicit focus on the confirmation and Escape/Keep playing cancellation.

First run keeps token entry visible, masked, and labeled, with OS-vault versus session-only semantics and an optional creation/invite guide. No tutorial storage or new wizard is added. Authentication reveals destination selection without joining voice. The validated returning destination keeps the existing startup bypass. Empty playback invites a link; a pending queue retains a usable Play Queue action. Idle has no disabled Pause/Stop or repeated Ready phase line; idle volume stays in the permanent audio footer. The active track, timeline and transport retain their existing controller ownership. Stop remains available while an accepted Play/Next request awaits its controller snapshot.

Help is now application-owned using Base TooltipOverlay/TooltipRequest and its anchor-aware Positioner. A 300px maximum-width surface wraps within viewport-minus-32px dimensions. Open/close transitions cancel both visible and delayed help, and help is suppressed while menus or settings are active. Pointer ownership prevents an old trigger's leave event from hiding a newer tooltip; keyboard F1 help is not dismissed by pointer modality changes. Escape, ordinary key navigation, pointer actions and window activation changes dismiss help. Required Queue options explanations are inline; import explanations live in the Import playlist tooltip. No dependency or priority/z-order workaround was added.

Semantic rhythm: 4px title/status pairs and frame/actions/status inside the composer, 8px related controls, 8–16px between regions as specified in Main player cohesion, 16px root inset. The minimum-size error-plus-import case keeps two complete 44px rows inside the actual clipped viewport. Queue insertion is confirmed by the controller snapshot: the composer's fixed-height status line and a status check acknowledge it without moving the list (see Main player cohesion). No optimistic playback/selection or extra animation was introduced.

Evidence and the independent Impeccable/UI UX Pro Max assessments are kept outside
this repository, as is the implementation specification. The image gallery shows
compositor captures, not an HTML implementation. Native XWayland evidence does not establish native Wayland, Windows runtime, live Discord audio, assistive technology or fractional scaling acceptance.

## Main player cohesion (2026-11-01)

This implementation supersedes earlier transport-volume, three-action rows and composer shortcut glyph descriptions. The Signal Ledger palette, native typography and controller semantics remain. The candidate comparison and the native evidence, with its limitations, are kept
outside this repository.

**Composition.** A compact connection header leads into the real track, state/time/seek line and transport when applicable, then music entry and a flexible collection. A permanent footer owns Playback preferences and Bot volume. Default region gaps are 12/16/12px; at heights of 620px or less they are 8/12/8px. Related controls retain 4/8px spacing and the root retains 16px insets. Ready with an empty queue omits the listening region entirely; the composer follows the header directly. Pending idle tracks expose a content-width Play Queue. Setup guidance and factual transitional headlines remain.

**Listening.** Track titles are 24px on a 30px line at the default size, 20px on 25px at minimum height. State, measured elapsed/duration and the native seek slider share one line. A 104px state slot accommodates Preview and Seeking without resizing the slider during a drag; keyboard and accessible seek semantics remain controller-owned. Pause/Resume 96px, Next 112px and Stop 32px form a content-width transport group. No disabled idle transport or simulated progress appears.

**Volume.** The footer is outside scrolling content, separated by one quiet top rule. Playback preferences stay on the left; a bounded 220px group on the right contains speaker, Bot volume, the native slider and a readable 14px mono percentage. Position is stable in idle, loading, playing and paused states, including an empty queue. It controls the bot stream, not system/device volume. No popover is required to adjust it. Keyboard arrows, Page keys, Home/End, coalescing, commit and controller rollback are unchanged.

**Music entry.** One 40px frame holds the native editor and 32px Play now. Add to queue, an icon-only Queue next (list-start icon, accessible name and tooltip "Queue next. Plays after the current track and replaces nothing.", disabled with "Queue is full. Remove a track to add another." at 100 entries) and explicit Import playlist are quiet ghost actions beneath it. Queue next is icon-only because a labelled button does not fit beside Import playlist at 420px. Enter/Ctrl+Enter live in tooltips and F1 help rather than visible technical glyphs. Empty submission gives local actionable guidance and sends no empty Play request. Every edit retires local validation. Editing also retires an old completed/failed import message; a running import remains visible, and a changed controller import status is shown anew. The fixed 16px Status line preserves geometry and prioritizes current import feedback, controller-confirmed insertion, then link recognition. Confirmed insertion clears only unchanged submitted text and marks the added entry with a check in the status line. Added to queue shows its position; Queued next and Moved to next appear only while that entry is still first, so they never claim a stale position (a stale move shows nothing). The status puts the fixed Repeat Track note before the title — `Queued next: Repeat Track is on; press Next to play it. {title}` (and `Moved to next: …`) — so only the title truncates; without Repeat Track it stays `Queued next: {title}`. Playback, queue insertion and playlist import are never claimed optimistically. Paste never submits.

**One track-row system.** Queue, History and Favorites use a shared 44px row shell with 8px horizontal padding, 14px title, quiet 12px mono measurements, a reserved scrollbar gutter, full-title accessible text/tooltips, restrained hover and keyboard focus. Rows are flat; they do not silently start playback. Queue has quiet ordinals and a visible More trigger; non-next titles use the plain foreground colour and the medium weight of the next title alone distinguishes it. History has an explicit leading Replay button, title, aligned duration when known and the same More trigger. Favorites has an explicit leading Play now, title, known duration and the same More trigger. No fabricated metadata or artwork is added.

**Actions.** Queue More exposes Move to next, Move up, Move down and Remove from queue; unavailable moves retain native disabled controls. Move to next is disabled on the first row and while the controller is not ready, never by a full queue. After a Move to next acknowledgement, if focus was in the moved row or its menu, the list scrolls to the new first row and focus lands on its More button. Alt+Up/Down and Delete remain direct row shortcuts. History More exposes Add to queue, Queue next and Forget from History; Replay is explicit and its accessible help explains that it replaces current playback. Queue and History membership actions and the Favorites row operations follow the Favorites section below. Tab/Shift+Tab traverse every row, Up/Down and Home/End reveal logical rows, and arrows/Tab navigate enabled native popover buttons. Enter/Space activate once, Escape dismisses, and focus returns to the trigger or a surviving neighbour/input after controller changes. Queue focus follows stable IDs; History and Favorites menu operations capture URL identity and focus follows the same URL across insertion, closing the obsolete menu. Snapshot removal reconciles open menu targets. Clear History retains confirmation and keyboard cancellation recovery.

**Context.** Counts appear once per tab: Up next N (Full at capacity), History N and Favorites N. Only History shows Clear history beside the collection navigation. Playback in the footer keeps Repeat, Remember queue, Continue on error and Clear queue available from every collection without competing with History actions.

**Focus-visible.** GPUI already tracks per-window modality and refreshes when it changes. Kit Button 0.7.3 paints raw focus; Select also paints a focused border independently of its focus-ring option. `src/app/ui/focus.rs` adapts Kit's button option through one window policy; the native selector keeps its behavior with appearance supplied by that same policy. Base confirmation uses `focus_visible`. Sliders gate their reserved border through the window policy. URL/token inputs retain a brighter neutral editing boundary for pointer focus and brass for keyboard focus; token validation may explicitly emphasize recovery. Actual focus, native activation, accessible names, disabled state and selection semantics are preserved. Pointer hover/press remain native. Typing only affects the actual focused editor. No replacement input event tracker, focus-clearing hack, global accessibility suppression or backend patch is introduced.

**Evidence boundary.** Tests and native screenshots establish the exercised Linux X11/XWayland offline states and intents. They do not establish live Discord audio, Windows runtime, assistive-technology output, fractional scaling or owner acceptance. No performance gain is claimed.

## Colors

The palette combines warm charcoal, warm white and brass. Frontmatter colors are the established opaque sRGB values from `src/style.rs`; preserve semantic roles rather than choosing new colors per component.

### Primary

- **Brass**: the current primary action, playing/paused state, selected tab text/underline, focus, caret and slider thumbs. Active repeat receives subtle text emphasis on its ghost disclosure trigger, with its mode available in the tooltip and accessible label.
- **Brass hover / pressed**: native primary pointer states.
- **Brass ink**: dark text on filled brass controls.

### Semantic

- **Healthy**: the small Discord connection dot; healthy connection text stays muted.
- **Danger**: failed connection, error state and error text.
- **Danger fill / hover / pressed**: error-callout backing and native destructive-button states. Stop stays ghost because stopping playback is reversible.

### Neutral

- **Canvas**: root window, lists, tabs and scrollbar backing.
- **Surface**: input, neutral controls and native popovers.
- **Hover / pressed**: neutral interaction, row hover and native selection fill.
- **Text / muted**: primary content versus connection, counts, measured time, empty guidance and placeholders.
- **Control border**: neutral-button/input boundaries, slider bar and scrollbar thumb.
- **Separator**: quiet structural rules, never the only actionable-control boundary.

**The One Primary Rule.** The main player has at most one filled brass action: usable Pause/Resume while Playing/Paused; Play now in other phases. Add to queue, Queue next, Next, Stop and disclosure triggers retain their native neutral or ghost treatment. State, focus and selection may use brass without becoming competing filled actions.

### State and contrast contract

Selected tabs use brass text and underline. Text selection uses `pressed`; the selected search result row carries a 1px brass border over its fill, with a transparent border on unselected rows so content never shifts; the keyboard focus ring is unchanged. Playback error presence overrides playback-state color. Otherwise Playing/Paused use brass and other phases muted text. Disabled availability remains controller-owned and uses kit subdued, noninteractive states.

Check actual background pairings: target at least 4.5:1 for normal text and 3:1 for large text and actionable boundaries. Color accompanies explicit words or a playback symbol. Preserve a visible focus boundary or kit inner focus line on interactive controls; informational state symbols have no focus treatment.

### Theme strategy

Dark remains the existing default. `style::init` calls `Theme::change(ThemeMode::Dark, None, cx)` then `Theme::update(cx, ...)`; update palette, font size, radii and shadow policy through this synchronized API. Mutating `Theme::global_mut` alone can leave component tokens or the Base scrollbar theme out of sync. Light mode and a theme toggle are not implemented or verified.

## Typography

**Sans family:** Linux chooses once at startup from installed `Noto Sans`, then `Inter`, then `DejaVu Sans`. Windows prefers installed `Segoe UI`, then `Segoe UI Variable Text`, then `Arial`. Otherwise retain the kit-resolved system family. These are native candidates, not a CSS stack. Do not download fonts. Frontmatter omits a fixed family because resolution depends on the machine.

**Measurement family:** preserve `theme.mono_font_family` and its installed-family resolution. Mono is reserved for measured time, volume percentage and queue positions, not ordinary control labels.

### Hierarchy

- **App title:** `app-title`, semibold, for Grajek in the compact header.
- **Track title:** `track-title`, semibold, for the dominant single-line title or factual no-track headline. A no-track headline uses muted text and the same scale as the track title (24px/30px, 20px/25px at minimum height).
- **Body:** `body`, for row titles, empty guidance and default controls.
- **Label:** `label`, for connection, phase, counts, errors and notices.
- **Measurement:** `measurement`, with mono, for elapsed/duration, history duration and queue positions.
- **Volume measurement:** `volume-measurement`, with mono, in a reserved right-aligned slot.

The track title is 24px semibold on a 30px line (20/25px at minimum height); body/control/list titles and volume are 14px. Connection and playback metadata use 12px on a 16px line; errors use the same 12/16 rhythm. Measurements and queue positions retain the native mono family. Kit sizing uses a 16px rem, independently of the player's 14px body role. Body titles and controls keep their established size at minimum height.

**The Measured Data Rule.** Align changing digits with mono. Keep titles on one line with an ellipsis and full-text tooltip; do not shrink body titles below their established size to solve density.

## Layout

The root is a vertical flex composition with a true 16px inset. Section gaps are unequal and set in Main player cohesion above; body type and controls keep their sizes at the 620px minimum height. `style::space` names the shared 4px tight, 8px group, 12px detail and 16px section/inset values; kit utilities use the same 16px rem. Title/state/timeline/transport use a 4px internal cadence, the input/actions use 4px, and audio volume has its own permanent footer. Outer overflow stays hidden. Default window: 520×660; minimum: 420×620. These are native constraints, not web breakpoints. Larger windows reveal more list rows rather than enlarging controls.

The player orders: compact header; the listening block for the current state (none when idle and empty); the composer (36px pill field with one trailing button, and the fixed 32px row that carries labelled capsules or one status capsule); collection navigation with Queue options; flexible scrolling list. Collection navigation is the segmented tabs (see Collections, rows, menus and footer). Spacing separates the player from URL entry; no player separator is needed. Input and transport remain fixed while lists scroll. An absent timeline creates no empty sibling or residual gap.

Established player geometry:

- Transport keeps its 32px round buttons. The composer field is a 36px pill (left padding 12, right 5) with a 16px leading icon in tertiary and a 26px trailing button whose hit area extends to 32px: Play on accent while nothing plays, Plus on raised while Playing or Paused, Search on raised for a query. The row's capsules are 28px, full radius, raised, 13px text with 12px padding and a 6px gap; the status capsule is 28px, card colour, padding 10/14. At 420px the capsules yield to ellipsis before they ever leave the row. The field and the row keep an 8px gap. The placeholder reads "Add a link or search YouTube" and "Add a link or search" at 420px; the kit repaints the placeholder in its theme's muted foreground on every render, so it cannot be styled per state and a resize must re-send the width's text.
- Pause/Resume reserves 96px; Next/Play Queue reserves 112px; Stop is a 32px square ghost icon with an explicit accessible label and tooltip. Play Queue omits the skip icon so its full label fits.
- Volume occupies a bounded 220px footer group. Transport retains its content width.
- State symbol is 12px and unboxed; no square stamp or reserved decorative tile.
- Shared rows are 44px high. A visible 24px More trigger exposes row operations; History also has explicit Replay. Queue positions reserve 24px; History durations reserve 40px.
- Underline tabs retain native small height. Queue options popover content is 300px wide.

Lists use flexible height, zero minimum height and native vertical scrollbars. Titles grow and truncate; positions, durations and actions retain their slots. Preserve two full rows in the stressed minimum-size layout, including error and import feedback. Avoid a redundant pending-count line or an additional queue toolbar.

Windows retains the native titlebar and GPUI DPI-aware window/input APIs, the same palette and compact dimensions, and installed platform typography. Native Windows interaction and mixed-DPI behavior require runtime verification.

## Elevation & Depth

No decorative surface shadows: `theme.shadow = false`. Depth comes from tones, fine separators, control borders and native interaction states. Popovers use the existing surface tone. The kit's `theme.focus_ring = false` selects its supported single-line focus rendering: bordered controls tint their boundary; filled buttons draw a contrasting inset line; ghost buttons draw an edge line. Keyboard focus stays visible without an outer halo. Slider wrappers keep their reserved focus boundary.

**The Flat Surface Rule.** Separate content through alignment, tone and a quiet rule. Do not add raised cards, glass, gradients or glow to manufacture hierarchy.

## Shapes

Use the frontmatter control radius and existing large-radius token. List rows and error callouts use the control radius; slider thumbs and the small connection dot stay round. Native neutral buttons and inputs retain their boundaries. Filled primary and ghost buttons retain native borderless geometry.

The playback-state symbol has no background, border, button geometry, hover behavior or focus target. Volume and seek wrappers reserve a transparent border at rest and switch to brass for keyboard focus without shifting layout.

## Components

### Buttons and priority

Keep native `Button`, theme variants, keyboard handling, disabled logic and accessible labels. Pause/Resume is the filled primary while usable in Playing/Paused; Play now supplies that emphasis in other phases. Play now remains available according to the existing controller gate even while playback controls carry the visual priority. Add to queue, Queue next and Stop stay ghost; Next remains neutral.

Row action triggers remain always visible native ghost buttons with explicit accessible labels and tooltips; their operations live in shared native popovers. First/last queue moves retain disabled logic. Clear history keeps its existing two-step confirmation, danger Yes, clear and separate Cancel.

### Header and Discord context

Keep Grajek, factual connection status and destination context distinct. The connection dot and text report actual availability/voice state; a selected server/channel does not imply connection. Safely truncate server/channel names separately from connection status and retain full-text tooltips. Leave voice remains a visible small ghost action. Settings uses a 32px gear icon with a Discord settings accessible label/tooltip; it becomes a back arrow with Back to player semantics in settings. Both remain keyboard reachable at both sizes.

Leave voice stops audio and leaves voice while preserving pending entries. Stop only stops audio. Controller snapshots own leaving/success/failure states. Losing the focused control restores focus to the URL input. Do not encode tray behavior in this header contract.

### Playback identity, time and seek

The dominant title precedes an inline state row: a 12px informational symbol, explicit phase and monospaced elapsed/duration. Playing uses Play; Paused uses Pause; Ready/Error use Square; transitional phases use Ellipsis. The symbol is not interactive and is never rendered as an outlined transport stamp. Existing Preview and Seeking… status temporarily occupy the phase text slot during seek interaction.

Without a visible track, the headline follows actual phase. A ready bot shows no headline (the composer leads); transitions and setup speak: Starting Grajek…, Joining voice…, Preparing your track…, Stopping playback…, Leaving voice… or Playback stopped. Unavailable Ready/Error instead shows Connect to Discord; unavailability must not erase a real leaving/starting transition. A visible track lacking a title uses Untitled track.

Known nonzero duration exposes the existing native progress slider beneath title/state/time. Unknown or zero duration and live media retain elapsed time without a fabricated seek range. Drag previews remain local; release sends one controller-owned seek and returns to confirmed position until the result arrives. Preserve track identity, disabled capability checks, native accessible seek actions and focus recovery. Focused Left/Right, Page Down/Up, Home and End retain their existing meanings.

### Volume

Keep the speaker icon, Bot volume label, native slider and right-aligned mono percentage inside the permanent audio footer. Volume2/VolumeX follows the actual percentage. Bar uses control-border; thumb uses brass. Preserve Tab availability, the reserved focus border, arrow/Page/Home/End handling, live watch updates, release persistence and controller rollback. This is a composition change; volume ownership remains unchanged.

### Playback and seek errors

The danger callout sits immediately below the playback group, before link entry. It displays the playback error or, when absent, the seek failure. Keep native Alert semantics, a maximum two-line clamp, full-message tooltip, existing padding and control radius. Independent import feedback must not replace this error or alter playback phase.

### Link input and playlist import

Use the existing full-width native input with the current Paste YouTube link placeholder and accessible label. Preserve input handling, selection, focus/caret, controller gates and test-support identifier. Enter invokes Play now; Ctrl+Enter adds a single video to the queue. A watch link containing a playlist still keeps single-video behavior for those actions. Pasting alone never starts playback or import.

The URL frame is the sole owner of its 1px boundary; the embedded native `Input` uses `bordered(false)` and keeps editing, selection and accessibility. The kit otherwise paints both its input border and an outer focus ring. A neutral boundary becomes brighter on hover/pointer editing and brass on keyboard focus, without changing geometry. This frame supplies hover styling because kit Input does not expose that builder API. Do not add another wrapper border or suppress the replacement focus indicator.

URL focus retention is intentional: startup/Play prepare the next link, native mouse buttons preserve typing focus, and disabled-control recovery returns here. Snapshot updates do not automatically blur the field. Capture focused and unfocused states explicitly.

The trailing button is the phase's primary action (Play now, Add to queue, Search YouTube); the row beneath the field carries the labelled capsules — Play now, Add to queue, Queue next and Import playlist for a link, a single Search YouTube for a query — or one status capsule. The row is always reserved at 32px, 8px under the field and 14px above the collections, so typing, confirming, importing and erroring never move the list. Import uses the current link, focuses the input afterwards and never starts or interrupts playback; while it runs the Import playlist capsule becomes Cancel import.

Import feedback shares the composer's fixed row as a status capsule (a native Status region with a full accessible message and tooltip; danger surface and an alert icon when the import failed). Preserve cancellation, pending-command protection, capacity rules and focus recovery when import finishes. No fabricated progress percentages or automatic paste action are introduced. The status capsule appears only after the snapshot that confirms or refuses an action: a critically damped spring with a 0.25s response and damping 1.0 slides it 4px up while fading in, and reduced motion keeps a plain 150ms fade. Confirmed insertions read "Added as #N" followed by the title in text secondary; Queued next and Moved to next keep their leads, and the Repeat Track note lives only in the tooltip and accessible name as "Repeat Track is on. Press Next to play it.".

### Queue options and navigation

Collection navigation is the segmented tabs described in Collections, rows, menus and footer. The pending count appears once in Up next, with Full at capacity. The Playback menu in the footer makes queue preferences available from History and Favorites too. No pending-count header or separate queue-preferences toolbar remains.

Queue options is a native `Popover` with left-aligned Repeat, Remember queue, Continue on error and Clear queue actions and a trailing native chevron. Its small ghost trigger uses subtle brass text when repeat is active; tooltip and accessible label expose the actual repeat mode. It does not become a second filled primary. The repeat row labels and cycles Off → Repeat Track → Repeat Queue, preserving saved controller semantics: only successful natural completion repeats, and Next/Stop bypass repeat. Remember queue and Continue on error render saved preferences without optimistic state.

Clear queue removes pending entries and cancels an active import while preserving the current track. It is disabled until the controller is ready and whenever both queue and import are absent. Keep its access from any collection. History retains its tab count, notices and clear confirmation.

Native popover triggers retain keyboard activation. Scoped `PlayerMenuControl` Enter/Space activation keeps menu controls from losing activation to the popover binding. Escape closes a popover and returns focus to its trigger. Section changes close Queue options; opening Settings or losing gateway availability closes both menus. Gateway loss also recovers input focus. Ctrl+1/Ctrl+2/Ctrl+3 switches Up next/History/Favorites; do not claim arrow-key tab navigation was added to kit tabs.

### Lists and empty states

Rows retain one-line titles, full-title or explanatory URL tooltips, mono positions/durations and always-visible action triggers (see Main player cohesion). Loading title… and Title unavailable remain factual and playable according to controller gates. Hover uses the native list-hover color. Queue/history scrolling, keyboard row navigation and accessible labels remain unchanged.

Empty guidance is one short truthful line, left-aligned near the list top, never a restatement of the composer. Avoid decorative icons or a centered hero. Persistent History notices remain metadata-sized and clamp to two lines.

### Discord setup and settings

Settings retain their existing flow and controls; shared rem, focus and header refinements also apply there. Keep compact native settings, masked token entry, a secure-storage/session-only radio choice with one "Connect a bot" action, progressively disclosed help and named server/channel choices. Disabled choices explain recovery; full-name tooltips and visible keyboard focus remain. Confirm active-playback interruption before changing destination. Setup captures are regression context, not evidence of a new settings design or verified tray wording.

### Playback component recovery (2026-11-08)

Settings and startup share a native **Playback components** surface on Windows and Linux.
Separate flat yt-dlp and Deno rows show factual Missing, Not checked, Checking, Ready
or Needs repair states. A successful bounded version check, not file presence, earns
Ready. Preserve the existing 14px body, 12px supporting text, warm palette and native controls.

The fixed heading and action region frame a scrollable diagnosis/Details area.
Download/Repair is the sole filled brass action; real byte progress, cancellation,
background continuation, retry and return remain available at minimum size. Details
discloses versions, paths, sources, checksums, licences and full failure diagnostics.
No download starts without consent. Completion never starts playback. The panel
restores player/settings focus on dismissal; queue and Discord state stay untouched.

Windows repairs publish under LOCALAPPDATA/Grajek/tools without changing PATH or
the installer copy. Failed or cancelled downloads preserve previous tools.
Offline native captures are in `.impeccable/review/components/after`; real GitHub
download acceptance remains separate from fixture installation and native layout checks.

### Motion and rendering

Motion is clocked by the window or the view rather than element state, so virtualized rows scrolling away and back or a Settings round-trip cannot replay a finished pulse. Pulses confirmed by the controller animate colour/opacity; the view transition and the height reveals are user-driven and animate offset and height. The menu enter is the one element-keyed exception, safe because its panel unmounts when it closes. A frame is requested only while motion runs. Inventory:

- **Arrival — 200 ms `ease_out_cubic`:** the track title and the state symbol/word settle from muted to their resting colour when the controller confirms Playing for a new `track_id`. Pause/Resume of the same track, volume, position ticks, Settings round-trips and startup into an already playing track never pulse.
- **Queue mark — 240 ms:** a brass wash (`primary` at 0.16 opacity, fading out) on the queue entry the controller confirmed as added or moved — add, Queue next, Move to next, insertion from Favorites/search, confirmed Move up/down — keyed on the consumed landing, never on a retained enqueue result. The row holding keyboard focus is skipped (the wash would overwrite its focus background); an unanswered move request expires after 2 s.
- **Saved settle — 200 ms:** every `Saved` chip (now-playing, queue, history, search) settles from muted to brass after a controller-confirmed save, keyed on the canonical URL; the Save heart's fill takes the same trip while its icon springs 0.8 to 1 without overshoot on the shared critically damped 0.25 s spring.
- **Error/notice callouts — 150 ms:** opacity 0→1 when the displayed message changes; never at startup or on an unrelated re-render. Geometry and the 44px reflow are unchanged; no slot is reserved.
- **Menu enter — `POPOVER_SPRING`:** the contents of the Playback menu, the History actions menu and the queue, History and Favorites row menus fade 0→1 while sliding down 4 px on open on a critically damped 0.3 s spring (a plain 150 ms fade under reduced motion), inside a panel surface that appears at once (the kit paints the surface and its shadow outside the app's content, and its shadow helper is crate-private); closing stays instant and the final position is unchanged. The panel mounts only while open, so element-keyed state cannot outlive the open and legitimately replays each time. The route menu follows its own enter: 6 px above its resting place on a critically damped 0.3 s spring, a 150 ms fade only under reduced motion, closing instant. Settings uses the kit `Select`, whose popup keeps its internal 150 ms/8 px enter and offers no injection point.
- **View transition — 160 ms `ease_out_cubic`:** when `settings_open` flips, the incoming surface fades 0→1 and slides 12 px: Settings enters from the right, the player returns from the left. The outgoing surface is instant, the first render only records the view so a window that starts in Settings never animates, and a Settings round-trip never replays a finished pulse.
- **Height reveals — 180 ms `ease_out_cubic`:** the credentials panel, the Preferences disclosure and the bot setup guide in Settings open and collapse through a measured, clipped height reveal on the view's clock. A panel already open when Settings mounts is adopted at full height. Reduced motion mounts the panel bare, because the kit reveal asks for a frame to measure it.
- **Playing dot — one-second cycle:** while consecutive snapshots show the position increasing, the state dot's opacity and size dip and return (see Playing indicator under the stage card); two reads without progress finish the cycle and rest. Frames run only while the dot pulses.
- **Pause/Resume swap — 200 ms colours, 0.25 s spring icon:** a confirmed Pause or Resume of the same track springs the accent icon's scale 0.8 to 1 without overshoot while the title and slider colours travel between their Playing and Paused rests over 200 ms `ease_out_cubic`. Reduced motion swaps both instantly.

Native hover/focus and existing kit loading behavior remain. Preserve elapsed snapshots, controller-owned seek behavior and volume coalescing. Search results and Components do not fade, and Settings only enters through the view transition. The playback-state symbol is never an audio meter; the Playing dot may pulse only while the position advances, and it is otherwise static. Do not infer changes to kit animation defaults from the redesign. Reduced motion — the platform preference (the XDG portal on Linux, SPI on Windows, NSWorkspace on macOS) or `GRAJEK_REDUCE_MOTION` set to anything other than empty/0 — jumps straight to the resting values and requests no frame. Evidence boundary: stills and headless tests establish pulse identities, durations and lifecycle; live compositor motion is not captured.

The composer's 10px step when audio confirms is closed by the stage card: its title, channel, seek and times slots are reserved, so a phase change never moves the composer or the collections below it (see Stage card, header and phases).

## Decisions — Grajek 2.0

- **D2 (channel line).** The current track's YouTube channel is a snapshot fact: yt-dlp's `channel` field with `uploader` fallback, normalized like the title and absent when neither is reported. It is labelled as the channel; an artist is never derived by parsing the title.
- **D4 (shadows).** Shadows are allowed on popovers and the route menu only. Every other surface stays flat; depth comes from tones, separators and control borders.
- **D7 (Enter while playing).** Enter and Ctrl+Enter follow the controller phase. While Playing or Paused, Enter adds to the queue and Ctrl+Enter plays now; in every other phase Enter plays now and Ctrl+Enter adds to the queue. Search queries keep Enter as Search YouTube. Tooltips and F1 help state the current phase's shortcut, written as sentences.
- **D9 (Playing dot).** The Playing dot may pulse only while the position advances; it is otherwise static and is never an audio meter.
- **D10 (listener count).** The count of humans in the destination voice channel is a snapshot fact the gateway confirms. Voice states seed it per guild; bots and Grajek itself never count. It hides while the gateway is disconnected, after a resume that cannot be confirmed, and until a destination's first complete picture. Only the count reaches the UI; never a name, ID or avatar. A user whose bot flag arrives in neither the voice state's member nor the `GUILD_CREATE` member list counts as human.
- **D13 (window sizes).** Users have FHD or larger screens, so the window grows instead of compressing the redesign: 520×660 default, 420×620 minimum, compact type scale and spacing at or below 620px.

## Do's and Don'ts

### Do:

- **Do** preserve Signal Ledger colors, native controls and installed platform font resolution.
- **Do** lead with the title and factual playback state, then transport and bounded volume.
- **Do** retain one filled primary, visible small header actions and quiet visible secondary actions.
- **Do** preserve the root inset, fixed controls, flexible lists and 44px row rhythm.
- **Do** keep explicit state text, visible focus, accessible labels and full-text tooltips.
- **Do** verify both native sizes, popovers, long text, loading, errors and disabled states against the final source.

### Don't:

- **Don't** repeat the link instruction in a headline, subline, label and empty list; the composer's placeholder and glyph hints carry it.
- **Don't** bring back a full-width brass bar, a one-item More menu, or a composer that moves relative to its state's listening block.
- **Don't** clear the link field, light a row or claim a queue insertion before a controller snapshot confirms it.
- **Don't** restore the outlined stamp, a separate volume row, inline preference controls or redundant pending count.
- **Don't** introduce artwork, waveforms, invented playback positions, optimistic phase changes or loading percentages.
- **Don't** add a retro hardware skin, music-note ornament, streaming-service navigation or SaaS dashboard vocabulary.
- **Don't** hide essential row actions until hover or remove focus feedback for aesthetics.
- **Don't** label a membership control Saved while it performs Remove, or let Save/Remove imply playback.
- **Don't** treat selected destination context as proof of connection or offline captures as live-service/platform acceptance.
- **Don't** treat stale sidecar previews or older PRODUCT tray claims as authority for this redesigned player.
- **Don't** use the middle dot character (U+00B7) in UI copy, tooltips, accessible labels, status text or docs. Separate facts with layout or sentence punctuation.

## Bounded YouTube search — 2026-11-16

The existing composer accepts a YouTube link or search query. Valid video links follow the phase-dependent Enter and Ctrl+Enter mapping (see Decisions); watch-list links import only through Import playlist. Playlist-only, unsupported and malformed URLs remain URL recovery cases. Plain text uses Search YouTube/Enter; Ctrl+Enter explains that a result must first be selected, and the query hint reads "Search, then select a result to add or queue next." The video-in-a-playlist recognition line reads "Video in a playlist. Play and queue actions use this video only."; it rides the fixed row beside the link capsules as a quiet muted line that yields to ellipsis first, because the four capsules cannot spare it more room at 420px. Empty input stays local. Normalize whitespace on submission and reject control characters and queries over 200 Unicode scalar values without truncating. Typing and paste never submit.

Search temporarily replaces the collection navigation with a 28px header ("{n} results" in 15/20/600 on the left, a Back text button on the right) and up to five 52px two-line result rows in the grouped list container (group colour, radius 12, a quiet rule between neighbours). The selected result's actions are capsules in the composer's fixed row: Play now, Add to queue, Queue next and Save or Remove; before a selection the row reads "Choose a result to play or queue it." in tertiary. Loading shows a "Searching YouTube…" capsule, no results read "No results. Try other words.", errors show the danger capsule, and missing components add an "Open components" capsule; the controller's action status stays visible beside the capsules for a retry. Keep the existing composer, listening region, transport and volume footer at both 520×660 and 420×620. Titles/channel/duration remain factual, with explicit unavailable labels and Live only when known, and the accessible name reads "{title}, {channel}, {duration}". No result is selected automatically. Selection alone has no effect; Play now replaces playback and keeps the queue; Add to queue and Queue next follow controller acknowledgement and current capacity, never interrupt playback, and close the search session with focus returned to the input; Queue next help reads "Queue next: {title}. Plays after the current track; does not interrupt it." Failed actions retain results for retry.

The controller owns monotonically identified transient sessions and one cancellable metadata process; replacement clears old actions immediately and waits for reaping independently of transport. Editing, Cancel/Back/Escape, Ctrl+1/2/3, Settings and components retire search; input text remains. Escape first respects existing popovers/tooltips. Completion never steals focus. Tab reaches results/actions; row Up/Down/Home/End reveal entries, Enter/Space only select. Full retained metadata is available through native labels, tooltips and F1. Search status/errors stay separate from playback and import. Missing components require explicit navigation and never rerun search automatically. Hide/show retains the same window and transient session; quit joins cancellation cleanup. A selected result joins Favorites only through an explicit Save; search itself exposes no saved collection or metadata schema.

## Favorites — 2026-11-17

Favorites is a local, newest-first collection of deliberately saved videos. It reuses the existing collection shell, native controls, Signal Ledger palette and controller-owned snapshots; it adds no new color, typography or component system. Save and Remove change membership only. They never join voice, prepare or start audio, reorder the queue, change repeat or record History; Play now remains the explicit replacement action.

**Membership controls.** The current track carries a small native ghost `Save`/`Remove` button beside its title with a separate confirmed `Saved` indicator. It appears whenever the controller supplies the exact active or requested canonical identity, including Joining/Preparing; preparation does not imply successful playback. Queue and History keep their existing More triggers and gain Save to Favorites/Remove from Favorites plus a quiet `Saved` membership indicator and accessible state; no extra row button is added and every existing action remains. In Find Music, the selected result's Save/Remove control is the fourth capsule in the composer's row, while the three playback/insertion capsules are unchanged; membership is carried by the flipped Save/Remove label and its accessible state. Save or Remove retains the search session, selection, input and focus. Visible actions read Save or Remove; a control labelled Saved never conceals a removal.

**Rows.** Favorites uses the shared 44px row shell with an explicit leading Play now, one-line title, known duration and the existing More trigger. More contains Add to queue, Queue next and Remove from Favorites. Missing title, channel or duration is described truthfully; a favorite with no title never reads as loading, because saving performs no lookup. Empty guidance reads "Keep discoveries here. Save a track from playback, Up next, History or Find Music." No row click autoplays and there is no clear-all action.

**Navigation.** The three tabs — Up next N (Full at capacity), History N and Favorites N — work at every window width, with Ctrl+1/2/3 selecting them and Clear history in the History actions menu, confirmed inside that menu. Resizing keeps the selected collection, and count-only snapshot changes never navigate.

**Focus and feedback.** Row, menu and focus identity uses the canonical URL; positions are only neighbour fallbacks. Inserting or removing another favorite keeps focus on the same URL and reveals it. Removing the focused favorite closes its menu and focuses the surviving neighbour's More; removing the last returns focus to the composer. Escape dismisses a menu and returns to its trigger, and section changes close menus. Membership changes and feedback render only after controller confirmation and never steal focus. Membership uses text and accessible state, not color alone; full titles and URLs remain available through native accessible names, tooltips and F1. A current-track control that disappears recovers focus without retargeting another row.

**Capabilities.** Save/Remove needs a running controller, not Discord availability, queue capacity or playback components. Favorite Play now, Add to queue and Queue next reuse existing controller paths and capability checks. Add to queue currently remains requestable at a full queue and receives the controller's refusal, while Queue next is disabled when full; Save/Remove stays available in either case. Capacity is 500 unique favorites: saving an existing member still succeeds, adding another is refused with "Favorites full (500 tracks). Remove a favorite and try again.", and nothing is evicted.

**Data.** Canonical URL identity collapses alternate supported URL forms into one entry. Repeated Save keeps the entry and its position; a later explicit Save may fill missing facts from metadata the controller already knows, in the order selected search result, then matching current playback facts, History and queue, without overwriting known facts, reordering or starting a lookup. Favorites persists independently of the queue and History projection, survives their clearing and restart, and never autoplays on restore. Disk-write failures stay visible through the existing persistent notice. An oversized edited list is reduced to the first 500 valid unique entries only after an exact original-file backup; a failed backup keeps the original, disables persistent writes with an explanation and still permits local management. An older release that rewrites state can discard favorites, so downgrade is not promised lossless.

**Evidence boundary.** Offline native GPUI interactions and compositor captures cover 520×560 and 420×480 on KDE Wayland and XWayland at scale 1, with maximum counts, History confirmation and URL-keyed focus recovery. These scripted snapshots do not establish controller persistence, Windows desktop interaction or live Discord audio; controller/storage tests establish persistence independently. Detailed commands, fingerprints and captures are retained in `.impeccable/review/favorites-2026-11-17/`.

## Stage card, header and phases — 2026-12-09

The Grajek 2.0 stage (issue #35). This section supersedes the listening-region,
header and transport-order descriptions in Main player cohesion; the Signal Ledger
palette, native controls and controller ownership remain.

**Header.** A 24px row: "Grajek" in the title style (17/22, 600, display family)
left, a 28px settings icon button right (ArrowLeft with "Back to player" semantics
while settings is open). While a stage card is on screen the header carries no route
controls: the route pill lives in the card's route row. With no card (idle with an
empty queue, or Discord unavailable) the header's middle holds the route pill and
its capsule.

**Stage card.** Muted surface, 14px radius, 16px padding (12 compact), no border
or shadow. Every slot is reserved, so a phase change never moves the composer:
a 24px route row holding the route pill, its capsule and, at the right end, the
Save heart, the
display-family title on at most two lines at 22/27 (20/25 compact) with the full
title in its tooltip and accessible name, a channel line that keeps a reserved
18px slot and stays empty when the channel is unknown so a phase change never
moves the composer, a 26px seek row holding the kit slider only with a
confirmed nonzero duration, a 13/18 tabular times row (elapsed left, state mark
and word centered, remaining as −2:21 right; elapsed and remaining count
minutes without a leading zero; live and unknown durations show the elapsed time
only, with no slider), and the transport row centered with a 20px gap. The
playback error callout stays below the card, outside it, and is not
slot-reserved.

**Transport (issue #36).** Stop, play/pause, Next as round kit buttons in a
centered row with a 20px gap: the accent play/pause at 52px (44 compact) with a
22px (20 compact) icon in on-accent, Stop and Next on the raised colour at 36px
(32 compact) with 16px icons. The play/pause is the one accent button on the
player; the composer's Play now is quiet while a card is on stage. Accessible
names and tooltips are sentences: "Pause", "Resume", "Stop playback and keep
the queue", "Skip to the next queued track. Repeat is bypassed."; a disabled
button explains why in its tooltip. Stop stays available while an accepted Play
or Next waits for its snapshot, and losing a focused enabled control returns
focus to the link field. The confirmed Pause/Resume of the same track springs
the accent icon's scale from 0.8 to 1 (0.25s response, no overshoot) while the
title and slider colours travel over 200ms; reduced motion swaps instantly.

**Seek (issue #36).** The slider is full width. While dragging, the elapsed
label shows the preview time and the state word becomes "Seeking…"; release
sends exactly one seek and the label returns to the confirmed position until
the snapshot answers. The slider width never changes between states, and the
keyboard stays Left/Right ±5s, Page Up/Down ±10s, Home and End. No duration
means no slider: live and unknown durations show the elapsed time only. A track
with a confirmed duration that cannot be seeked keeps its slider visible but
disabled, with the tooltip "This stream can't be seeked." While Playing the
slider keeps the kit's colours; Paused greys it: fill tertiary, thumb
secondary, time unmoving.

**Playing indicator (issue #36).** An 8px dot before the state word, decorative
and hidden from accessibility; the word carries the state in a Status role.
`PulseState` in `src/app/motion/pulse.rs` maps the truth: Advancing while
snapshots show the position increasing — opacity 1 to 0.45 to 1 and size 8 to
6 to 8px, one cycle per second, eased in and out, driven by the window clock —
Stalled once two seconds pass without a position increase; snapshots that carry
no new reading (queue, volume, search or favorites updates) are not reads, the
current cycle finishes and then the dot rests, and a recovering read keeps the
cycle it was in — and Static when paused, in transitional phases or under
reduced motion (a still accent dot). Frames are requested only while the dot
pulses.

**Phases.** `StagePhase` maps the controller snapshot; the card never shows
anything the snapshot has not confirmed, and an accepted Play or Next does not
invent a phase — only the transport's Stop follows the accepted request. The
card appears once the controller reports Initializing. Initializing shows
"Starting Grajek…" and an ellipsis mark with "Starting…". Connecting shows the
known title else "Joining voice…" with "Joining {channel}…"; Resolving shows the
known title else "Preparing your track…" with "Preparing…"; both keep only Stop
enabled. Playing shows the title in text colour with the pulsing brass dot and
"Playing" in accent; Paused dims the title to secondary, greys the dot and offers
Resume; Stopping and Disconnecting show the known title in secondary (else
"Stopping playback…" and "Leaving voice…") with "Stopping…" and "Leaving voice…"
as the state word, the channel line kept while known, and the transport
disabled; Error keeps the last confirmed title (or "Playback stopped") with a
danger alert mark and transport per the controller. Seek gestures occupy the
word slot with "Seeking…" while the elapsed label carries the preview time.

**Ready card.** An idle pending queue shows the ready card: "Ready to play"
(footnote, tertiary), "{n} tracks in Up next" (display style), "Starts with
{first title}" (callout, secondary) and a primary Play queue action. It reserves
the same title, channel, seek, times and action slots as the stage card, so
replacing it with any phase card never moves the composer. Idle with an
empty queue shows no card at all. Setup guidance while Discord is unavailable is
unchanged.

**Route pill, route menu and Save heart (issue #37).** The voice channel is
where the sound plays, so the destination is a route picker. The pill is a 24px
raised capsule with a 14px speaker icon, footnote text ellipsized from 160px and
a 14px chevron that points up while the menu is open. `RouteState` follows the
snapshot alone: Connected names the channel with the healthy icon and, while the
snapshot confirms a count, a capsule with a 13px users icon and the count in
tabular figures, accessible name "{n} listening" (a count change crossfades over
150 ms, instantly under reduced motion); Voice idle names the channel with a
"Voice idle" capsule; Joining shows
"Joining {channel}…"; Leaving shows "Leaving voice…"; reaching Discord (startup
or a credential check) shows "Connecting to Discord…"; Discord unavailable shows
"Discord unavailable" in danger; No destination shows "Choose a voice channel";
No bot shows "Set up your bot" and its click opens Settings instead of the menu.
The accessible name is "Playback destination: {channel} on {server}. Change
destination", with ", {n} listening" inserted before the period while the count
is known, or the state's own honest sentence. The menu is a 300px kit
Popover anchored under the pill on the raised surface with radius 12, a 1px
`edge()` top border and the kit's popover shadow: footnote "Playing in", the
channel in headline style, the server in footnote secondary, the factual
connection line in a Status role ("Voice connected, {n} listening" while the
count is known), the Server and Voice channel Selects shared
with Settings (same entities, labels and disabled semantics), a separator in
`edge()`, then Leave voice (logout icon) and Discord settings. A channel change
while playback runs routes the existing "Stop playback and switch?"
confirmation, which is shown in Settings and receives focus. While the menu is
open the stage card below the route row and the composer dim to 0.55 opacity.
Enter or Space opens the menu, a keyboard open focuses the first control, Escape
closes it and returns focus to the pill; the content slides 6px down from the
pill and fades in on a critically damped 0.3s spring (150ms fade only under
reduced motion) and closing stays instant, because menus mount only while open.
The Save heart is a 24px icon button at the route row's right end: an 18px
outline heart in text secondary, filled with the accent once the snapshot
confirms the track is saved. The fill colour and an icon scale 0.8 to 1
(critically damped 0.25s spring, no overshoot) start only after the favorites
snapshot confirms the change, keyed on the canonical URL like the Saved chip
beside it. Accessible names "Save to Favorites" / "Remove from Favorites"; the
tooltip names the track.

## Settings, first run and copy — 2026-12-09

This section supersedes the earlier settings surface, header and first-run descriptions for Grajek 2.0. Controller semantics, snapshot ownership and the native evidence boundary are unchanged.

**Settings screen.** The surface carries its own header: a 28px ArrowLeft icon button (accessible name and tooltip "Back to player") beside "Discord settings" in the title style (17/22, weight 600). The duplicate "Back to music" accent button is removed; the player header's gear opens settings as before. Content sits 24px above each section heading (headline style 15/20, weight 600) with 8px below, and each section's content sits in a group container (`style::group()` background, radius 12, padding 12):

1. **Bot**: a status dot (green when connected, danger on failure, muted otherwise), the factual status text, and "Change credentials" as a visible 28px secondary button. Failures, storage notices, environment-credential notes and the token flow stay in this group.
2. **Playback destination**: footnote labels "Server" and "Voice channel" (12/16, text secondary) above 32px kit Selects on the card background with radius 8, each with a 32px round Refresh icon button beside it (tooltips "Refresh servers" and "Refresh channels"). The tertiary helper "Unavailable channels show the reason in the list." is always present; option rows keep 48px minimum height with the disabled reason on its own line, and the controller-owned selected-destination Status remains while browsing another server.
3. **Preferences**: the disclosure keeps the 180ms height reveal; the group holds the kit Switch row "Keep playing when the window closes".
4. **Playback components**: 40px rows with the tool name on the left and the state on the right ("Missing", "Not checked", "Checking…", "Ready" in green, "Needs repair" in danger, other states muted); the repair reason stays under its row. "Download" or "Repair" is the only accent button on the screen (a secondary progress action while a download runs, and no action at all when both components are ready) and opens the existing components surface; "Check components" stays a ghost action. Real byte progress remains inside the components surface.

**Destination confirmation.** Changing a destination while playing mounts a group on `danger_surface()`: "Stop playback and switch?" (weight 600), one consequence sentence naming both channels ("Music stops in {old}. The queue stays and you can start it in {new}." with a truthful fallback when a name is unknown), then "Stop and switch" in the danger fill (it receives focus) and "Keep playing" secondary. Escape equals Keep playing.

**First run.** With no bot or no destination, the player area shows a stage-matching card (card background, radius 14, padding 16, compact 12): the footnote "Set up" in tertiary, the display text "Connect your Discord bot" or "Choose where to play", one sentence in text secondary ("Grajek plays music through your own Discord bot. Paste its token to connect.", or "Pick the Discord server and voice channel where Grajek plays."), and the primary button "Connect a bot" or "Choose destination". The token flow in settings keeps a persistent "Bot token" label, the masked field, the radio choice "Save in the system keychain" or "Use for this session only", a primary "Connect a bot" button, the "How to create a bot" disclosure and the validation alert "Paste a bot token before connecting.".

**Height reveals.** Credentials, Preferences and the bot guide keep the 180ms measured reveal. A panel at rest now mounts bare: the kit's measured clip can under-report wrapped text inside a padded group and stay short forever, so the clip is only used mid-animation.

**Copy rule.** UI copy, tooltips, accessible labels and status text never use the middle dot (U+00B7); facts are separated by layout or sentence punctuation, as the existing Do's and Don'ts already require. The ratchet test in `src/app/tests/copy.rs` keeps the remaining counts owned by the collections issues; the composer and search rewrites have landed and their baselines are gone.

## Collections, rows, menus and footer — 2026-12-10

This section supersedes the earlier collection navigation descriptions: the 500px chooser boundary and the native collection chooser are gone, and with them the underline tabs, the pending-count header, the inline Clear history confirmation and the Playback disclosure. Ctrl+1/2/3 keep their meaning and the three collections keep their counts.

**Segmented tabs.** Collection navigation is one TabList row of three equal-width 28px segments (radius 6, horizontal padding 10, 8px gaps) labelled Up next, History and Favorites, with the live count beside each label in 12/16 tertiary tabular numerals. Counts hide at zero and read Full at capacity (queue 100, favorites 500). The active segment carries a muted background pill 8px below the composer; the pill slides between segments on a critically damped 0.3s spring keyed "sections-pill", reduced motion snaps it. Segments are plain focusable divs: Left, Right, Home and End move between segments and activate them, Tab passes through to the rows, and mouse down focuses the segment before selecting it. In History the row keeps a 24px "…" ghost button ("history-actions") at its right end.

**History actions menu.** The "…" button opens a 220px layer-2 popover anchored top right: the single item "Clear history" (disabled without a controller or an empty History). Activating it swaps the menu content to the confirmation: "Clear all N videos from History?", a danger "Clear history" button and a "Cancel" item. Cancel returns to the action list and steps keyboard focus back onto Clear history; the confirm sends the existing Clear History command, closes every popup and focuses the composer. Leaving the section or emptying the History closes the menu and forgets the question.

**Grouped rows.** Each collection scrolls inside one group container (style::group() background, radius 12, vertical padding 2, 8px below the tabs) that reserves a 16px right gutter for the scrollbar. Rows are 44px tall (10px horizontal padding, 2px row inset, radius 6, 10px gaps) with a 1px inset separator starting 50px from the row's left edge. Row states: transparent at rest, list_hover on hover, list hover plus a 1px inner accent line for keyboard focus (stronger than hover), the wash for pending changes, and the hover background while the row menu is open. Queue rows carry a 28px ordinal, the title and a 24px More button, with no leading action and no duration slot; History rows carry the 24px Replay action, the title, the duration slot and a 24px More button; Favorites rows carry the 24px Play action, the title, the duration slot and a 24px More button. The duration slot stays reserved when the duration is unknown. A saved queue row shows a 12px accent heart (Status role "Saved to Favorites") instead of the old text label, and History rows no longer label saved tracks.

**Next row.** The queue's first row is a 52px continuation of the stage (50px compact): the footnote "Next" in accent, the title at body emphasis (weight 500), and a second line naming when it plays. The line comes from the snapshot alone: "in M:SS" while playing with a known duration and Repeat Track off, "after the current track" when paused or the duration is unknown, "after you press Next" under Repeat Track, "Loading title…" while the controller resolves the title, "Title unavailable" when the lookup fails. The Next row carries no saved heart; its actions sit behind the same More button as the other queue rows. Empty collections get one calm sentence inside the group: "Nothing up next. Paste a link above.", "Nothing played yet. Videos appear here once they start playing." and "Keep discoveries here. Save a track from playback, Up next, History or search results."

**Menus.** Every popover shares the layer-2 look: the popover background, radius 12, a 1px edge() top border, 6px padding and the S1 shadow pair. Menu items are 28px ghost rows with radius 6 and 0.4 opacity when disabled. Content enters by sliding 4px down and fading on the critically damped 0.3s popover spring (150ms fade under reduced motion); menus mount only while open so state replays per open. The row menu is 220px; the Playback menu is 300px and scrolls at 392px. The Playback menu names its trigger in words ("Repeat off", "Repeat track", "Repeat queue") beside a 14px repeat icon that turns accent while active, so repeat never needs colour alone; inside, the Repeat footnote, three radio items whose selected one carries the check icon, the "Remember queue" and "Continue on error" switches, and "Clear queue".

**Footer.** The audio footer is a 28px row 10px under the list, with no border. It carries the Playback menu trigger and the volume group: a speaker icon (muted at 0%), the kit slider, and the percent in a 36px slot in primary tabular numerals. The group is 200px wide, 160px at the 420px window width; its accessible label stays "Bot volume, N%" and the visible "Bot volume" label is gone.
