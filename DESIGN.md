# MusiQ: design

## v1 pages

Home (recently added albums), All songs, Albums + detail, Artists + detail, Genres + detail, Folders, Search. There is a Settings page (`docs/pages.md` §19). The "Queue" page is opened with a button on the PlayerBar (§21); playlists are the seventh sidebar section (§22). The eighth section is "Download" (`docs/pages.md` §28). A track row is 48 px (a separate constant; `row_height` in the theme stays 32).

## Decisions after the mockup (task 2a)

These override the original design system. The current look is "variant B" (2026-12-30). `docs/mockup.html` shows the old look.

- No tabs.
- A 32 px cover to the left of the title in a track row.
- Right panel "Now playing" (`docs/pages.md` §26): a 300 px glass panel; cover corner radius 10 px; title 20 bold, title and artist centered, no heart; segmented tabs (`muted` container, selected `surface`); lyrics 19 bold, current line `accent`, past lines `muted_foreground`.
- Playing track: bold title, an animated `accent` equalizer in place of the number.
- Left strip 84 px: each section is 68 × 56 px (20 px icon, 11 px label below; short labels "Home", "Songs"). Normally the icon is `muted_foreground`; when active, the background is `foreground` 8%, the icon takes the section color and the label is bold. No `accent` background. In a short window the item shrinks, and below 46 px the label is hidden.
- Section colors (light / dark): Home `#2563EB` / `#7AA7FF`, Songs `#C2410C` / `#F08A55`, Albums `#15803D` / `#6FCF8E`, Artists `#7E22CE` / `#C79BFF`, Genres `#0F766E` / `#5ED3C6`, Folders `#A16207` / `#E8C15A`, Playlists `#BE185D` / `#F48FB1`, Download `#0E7490` / `#67D4F0`.
- PlayerBar is a 76 px capsule (radius 38): a round 52 px cover, a round 48 px play button in the middle; in a window wider than 1000 px everything is in one row (seek next to the buttons), in a narrow one seek is below the buttons. In the mini window 72 px, radius 14.
- The page action "Play" is a 40 px round icon button (`accent`). "Shuffle" sits next to it in the album header.
- A detail header is one row: title, count, buttons on the right ("← Back" to the left of the title; only in album detail on its own row). On a narrow page the playlist buttons move below the title.
- Settings are rows without boxes, with lines between them; the explanation is below the name, switches have no text. The equalizer is 10 vertical sliders.
- Minimum album card width 150 px. Artist and genre icons in a 36 px circle; playlist row 56 px. In Search the heading "Results for “…”".
- Dialogs: radius 18, capsule buttons and fields, title 20 (`theme::dialog`).
- Font Onest (SIL OFL), 400/500/600/700, embedded in the application (`crates/musiq-app/fonts`).

### Window frame

There is no OS title bar. Our 40 px bar has no panel (the background gradient shows through): on the left the `accent` icon + "MusiQ", on the right 46 × 40 px Minimize / Maximize / Close; hover `muted`, `danger` on Close. The folder picker dialog is the OS one.

### Glass look

Semi-transparent panels (left strip, page, PlayerBar) over a gradient background, 8 px apart, radius 14 (PlayerBar 38). No blur, the window is opaque.

Colors are in `#RRGGBBAA` format. `background` remains the base of the gradient.

| Token | Light | Dark |
|---|---|---|
| `muted` (hover, search) | `#0000000B` | `#FFFFFF10` |
| `muted_foreground` | `#5C5966` | `#B0ADB9` |
| `accent` / text on it | `#B93C0A` / `#FFFFFF` | `#F59060` / `#231208` |
| `border` | `#00000012` | `#FFFFFF14` |
| `border_strong` | `#00000024` | `#FFFFFF2C` |
| `accent-soft` | `#B93C0A1C` | `#F5906029` |
| `glass-hi` → `glass-lo` (panel gradient, 160°) | `#FFFFFFD1` → `#FFFFFF85` | `#FFFFFF12` → `#FFFFFF08` |
| `glass-edge` (panel border, 1 px) | `#FFFFFFE0` | `#FFFFFF1F` |
| `glow-1` | `#F7B28C` | `#36180C` |
| `glow-2` | `#B7C4F2` | `#1C2648` |
| `glow-3` | `#A9DDD3` | `#103530` |

Background: three radial gradients (color to transparent) over `background`. Center and size (width × height, relative to the window): `glow-1` 6% 4%, 60% × 75%; `glow-2` 96% 8%, 55% × 70%; `glow-3` 62% 108%, 65% × 70%.

When a color or alpha changes, measure the contrast of secondary text (≥ 4.5:1) again. 2026-12-30, from rendered pixels: secondary text in a selected row is 5.24 light, 4.67 dark; the `accent` link in the light theme is 5.21.

## Theme code

The theme is in `crates/musiq-app/src/theme.rs` (current values are there).

- `danger_hover`, `danger_active` (folder removal confirmation): light `#8D2A37` / `#7A2430`, dark `#F6B1B8` / `#E8919B`.
- `accent-soft` and the glass tokens are not in the cpui `Theme`; they are in `Glass` in `theme.rs`.
- The player's progress track is `border_strong`, the fill is `accent`.
