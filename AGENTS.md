# Project guidance

Before making changes, read `Ideation.md` and `PRD.md`. Treat them as the source of truth for product intent and requirements; keep implementation and documentation consistent with both. When they conflict, call out the conflict and follow the more specific requirement in `PRD.md` unless the user directs otherwise.

## Frontend design

Before creating or changing a user interface, read [the MyLink design system](docs/design/README.md) and its relevant specifications. Use its design tokens, responsive layouts and shared component patterns in React and Storybook. Reuse existing components when they satisfy the specifications. Document changes to the design system alongside their implementation and review applicable component states at phone, tablet and desktop widths. Product requirements in `PRD.md` take precedence.
