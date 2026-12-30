# Foundations

[Design system](README.md) | [CSS tokens](tokens.css) | [Components](components.md)

## Color

Use a light palette with a cool canvas, white file surfaces and deep teal interaction color. The six base colors establish the identity. Semantic feedback colors indicate transfer outcomes and remaining access.

| Role | CSS token | Value | Use |
| --- | --- | --- | --- |
| Canvas | `--ml-color-canvas` | `#EDF3F5` | Page background |
| Surface | `--ml-color-surface` | `#FFFFFF` | Forms, file panels, tables and dialogs |
| Ink | `--ml-color-ink` | `#172F3C` | Main text, headings and file names |
| Muted | `--ml-color-muted` | `#4C626D` | Metadata, descriptions and helper text |
| Action | `--ml-color-action` | `#00696B` | Primary actions, links, progress and selection |
| Outline | `--ml-color-outline` | `#6B8189` | Input boundaries, drop target and meaningful outlines |

| Role | CSS token | Value |
| --- | --- | --- |
| Action hover | `--ml-color-action-hover` | `#005356` |
| Action pressed | `--ml-color-action-pressed` | `#003F42` |
| Action tint | `--ml-color-action-tint` | `#E0F2F1` |
| Divider | `--ml-color-divider` | `#CEDDE1` |
| Focus | `--ml-color-focus` | `#2455B4` |
| Disabled background | `--ml-color-disabled` | `#DFE8EB` |
| Progress track | `--ml-color-progress-track` | `#D5E1E5` |
| Success | `--ml-color-success` | `#236342` |
| Success tint | `--ml-color-success-tint` | `#E6F4EB` |
| Warning | `--ml-color-warning` | `#875100` |
| Warning tint | `--ml-color-warning-tint` | `#FFF1D5` |
| Error and danger | `--ml-color-error` | `#A12838` |
| Error tint | `--ml-color-error-tint` | `#FCECEF` |
| Danger hover | `--ml-color-danger-hover` | `#861F2D` |
| Danger pressed | `--ml-color-danger-pressed` | `#661723` |

Apply state text over its matching tint. Use white text on solid action and danger buttons. Use muted text over the disabled background. Underline inline links and accompany status colors with readable text; include an icon when it improves recognition.

The light divider is for decorative separation. Use the outline color where a boundary identifies a control. Use the focus color for a 2px outline with a 2px offset so focus has a visible gap around solid buttons.

### Contrast

The intended pairings below have been checked using the hex values' relative luminance. Normal text requires at least 4.5:1 and meaningful non-text indicators at least 3:1 under the applicable WCAG AA criteria.

| Pairing | Contrast |
| --- | --- |
| Ink on surface / canvas | 13.92:1 / 12.42:1 |
| Muted on surface / canvas | 6.41:1 / 5.72:1 |
| White on action | 6.50:1 |
| Action on action tint | 5.61:1 |
| Outline against surface / canvas | 4.10:1 / 3.66:1 |
| Focus against surface / canvas | 6.92:1 / 6.18:1 |
| Success on success tint | 6.31:1 |
| Warning on warning tint | 5.86:1 |
| Error on error tint | 6.39:1 |
| Muted on disabled background | 5.15:1 |
| Progress fill against track | 4.87:1 |

Review contrast again for any new combination and in the rendered interface. The tokens establish the light theme baseline. Use the same semantic roles in any future theme and verify its contrast independently.

## Typography

Use **Atkinson Hyperlegible Next** for headings, file names, body text, form controls and links. Bundle the font locally with its license when implementing it. The fallback stack is Segoe UI, Arial and sans-serif. Use the browser's default root font size so people can adjust it.

| Role | CSS token | Size at 16px root | Weight | Line height |
| --- | --- | --- | --- | --- |
| Page title | `--ml-type-page` / `--ml-type-page-wide` | 28px / 32px | 700 | 1.25 |
| Section title | `--ml-type-section` | 22px | 700 | 1.25 |
| File name and prominent timer | `--ml-type-file` | 18px | 600 | 1.5 |
| Body, button and field | `--ml-type-body` | 16px | 400 body, 600 controls and labels | 1.5 |
| Metadata, helper text and errors | `--ml-type-detail` | 14px | 400 | 1.5 |

Use the wide page title size from 768px where space permits. Use normal letter spacing, sentence case and left alignment. Keep prose within 70 characters per line where possible. Use tabular digits for timers, progress percentages and numeric table columns so values can update without shifting the layout. Keep links and file names in the same readable family and preserve their original characters.

## Spacing and layout

Use a 4px base spacing scale through rem-sized tokens.

| Token | Value at 16px root | Use |
| --- | --- | --- |
| `--ml-space-1` | 4px | Label to helper text and compact metadata |
| `--ml-space-2` | 8px | Icon to label and label to field |
| `--ml-space-3` | 12px | Related controls and compact rows |
| `--ml-space-4` | 16px | Stacked fields, phone gutter, panel padding on phones |
| `--ml-space-5` | 24px | Form sections, panel padding on larger screens |
| `--ml-space-6` | 32px | Desktop gutter and separated sections |
| `--ml-space-7` | 48px | Major page spacing on larger screens |

- Page gutters use `--ml-page-gutter` (16px below 768px, 24px at 768px, 32px at 1024px and above).
- Center the main content in the viewport. Limit Share, Receive and account forms to `--ml-form-max` (576px). Limit broader lists and administration to `--ml-content-max` (1280px).
- Use 16px padding within panels on phones and 24px at tablet and wider widths. Allow panels to shrink to their container and text to wrap.
- Align control labels, file names, status labels and action groups to the start edge. Right-align comparable numeric table values on wider screens.
- Keep the main task near the top of the page with 24px vertical spacing on phones and 48px on wide screens. Allow the page to scroll naturally with the screen keyboard open.
- Use `--ml-control-min-size` for button and form-control target dimensions (at least 44px in both axes). Allow controls to expand vertically with their content.

## Shape, borders and depth

| Token | Value | Use |
| --- | --- | --- |
| `--ml-radius-control` | 6px | Fields and buttons |
| `--ml-radius-panel` | 12px | File handoff panel, drop area and dialogs |
| `--ml-radius-pill` | 999px | Progress track and compact status pills |
| `--ml-border-width` | 1px | Panel and control boundaries |
| `--ml-drop-border-width` | 2px | Dotted file drop boundary |
| `--ml-focus-width` / `--ml-focus-offset` | 2px / 2px | Keyboard focus |

Use flat surfaces with borders and spacing. Save rounded panels for the file handoff, dialogs and mobile records that need a clear grouping. Use continuous rows and separators within lists. Use the progress track height token (8px at the default root size).

## Icons and motion

Use a consistent outline icon family with rounded line ends and a 2px stroke at the normal 20px icon size. Reserve the 32px file icon for the file handoff. Pair unfamiliar icons with action text. Decorative icons are hidden from assistive technology. Icon-only controls require an accessible name and a full 44px target.

Use the 140ms interaction duration for changes to controls and menu visibility where helpful. Let file progress follow actual transfer events and timers follow their server deadlines. Respect reduced motion by removing optional transitions and animation. Completion feedback should remain visible and understandable without motion.

## Accessibility

Follow [PRD UI-01 through UI-15](../../PRD.md#responsive-design-and-accessibility), including WCAG 2.2 AA. Design for 320 CSS pixels and reflow, keyboard focus, text resizing, touch input and screen readers. Preserve the browser's high-contrast and forced-color behavior. Use native semantic elements, visible field labels and text-based state descriptions. See [Responsive design](responsive.md) for testing.
