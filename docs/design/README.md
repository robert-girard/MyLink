# MyLink design system

[Product requirements](../../PRD.md) | [Product intent](../../Ideation.md)

MyLink is a temporary, self-hosted file sharing tool. Its interface should feel like handing a clearly labeled file to someone: a sender knows what is being shared, a recipient knows what will happen when they download it, and both can understand the remaining time.

## Design specifications

Open the [HTML showcase](showcase.html) in a browser to explore the colors, type scale, interactive components and responsive layouts. The showcase uses local sample data, the shared tokens and a bundled copy of [Atkinson Hyperlegible Next](https://github.com/googlefonts/atkinson-hyperlegible-next) with its [font license](fonts/OFL.txt).

| Document | Use |
| --- | --- |
| [Foundations](foundations.md) | Palette, typography, spacing, layout, icons, motion and accessibility |
| [Design tokens](tokens.css) | CSS custom properties for implementing the foundations in React and Storybook |
| [Components](components.md) | Shared controls, transfer states, validation, feedback and content conventions |
| [Component roadmap](component-roadmap.md) | Dependency order, Storybook acceptance criteria and implementation checklist |
| [Responsive design](responsive.md) | Page layouts, role-specific behavior, mobile navigation and verification |

## Visual direction

- Make the file handoff the defining visual element. A single rounded, dotted drop area becomes a file summary, transfer progress and finally a copyable link. Keep the file name and current action prominent throughout.
- Use cool slate surfaces, deep teal actions and restrained status colors. Amber signals limited time. Red signals errors and destructive actions.
- Use Atkinson Hyperlegible Next for the entire interface. Distinct characters make file names, generated link words, sizes and timers easier to read.
- Keep sender and recipient tasks in narrow, left-aligned panels. Let administrative lists expand across the available width. Group each record's details and actions together.
- Use direct, sentence-case labels. Keep the consequence of sharing, claiming, retrying or canceling visible where the person makes that decision.

The visual identity comes from the consistent file handoff itself. The initial idea of an overview grid would make storage metrics and navigation compete with the file, so the central task panel is the primary composition for Share and Receive. Use the management views for administration.

## Product boundaries

[PRD.md](../../PRD.md) defines release scope, permissions, transfer behavior and acceptance criteria. Where the original ideation discusses multiple files, folders or multiple recipients, Release 1 uses one file and one browser-profile claim per share. The same profile can retry within the server-defined limits. Administrators may view share metadata and cancel shares. Administrator views omit the links, passwords and file contents of other senders' shares. File details stay protected until a recipient supplies the correct password for a protected share.

## Applying the system

1. Use the appropriate shared component and semantic tokens for each task. Implement missing patterns as reusable React components.
2. Apply the same component styles and tokens to the application and Storybook. Use [tokens.css](tokens.css) as the token source when integrating the product UI.
3. Document default, focus, disabled, progress, error and completion states where applicable. Include phone, tablet and desktop previews in Storybook, with realistic long file names, links and messages.
4. Verify against the responsive and accessibility requirements in the PRD, including keyboard, touch, rotation and the Playwright viewport matrix.
5. Update the corresponding specification and tokens together when the design changes. Track verified component milestones in the [component roadmap](component-roadmap.md).

The design system describes the intended product UI. The current Vite starter and example Storybook stories are scaffolding.
