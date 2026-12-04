# Nyxstudio Android UI refresh

## Design

- **Design Movement:** Monochrome editorial interface with a clearly visible black-to-white gradient field and kinetic loading cues (chosen; the existing editor already has a technical tool-first structure).
- **Core Principles:** high-contrast hierarchy, compact touch-safe controls, quiet surfaces, and motion only where it communicates state.
- **Color Philosophy:** black-to-white gradients carry the Nyxstudio identity across the loading shell and editor edge, while layered grays separate panels without visual noise. Semantic warning/error colors remain only for status meaning.
- **Layout Paradigm:** a thin command rail around an uninterrupted central viewport, with mobile-safe overflow rather than dense card grids.
- **Signature Elements:** Nyxstudio wordmark with a clipped/offset feel, gradient-filled mark, hairline separators, a visible black-to-white progress shimmer, and a soft monochrome loading halo.
- **Interaction Philosophy:** controls respond with short contrast and elevation shifts; content stays still while the interface confirms actions.
- **Animation:** use compositor-friendly opacity/transform animations for the web boot state and progress/status surfaces; use egui's short global interaction animation and request repaint only while a boot/status animation is active. Respect `prefers-reduced-motion` in the web shell.
- **Typography System:** system sans for labels and headings; monospace for diagnostics, FPS and asset counts. Strong weight is reserved for the Nyxstudio wordmark and primary actions.
- **Brand Essence:** a focused browser editor for shaping Roblox worlds on desktop and Android; precise, stark, mobile-ready. Personality: focused, technical, cinematic.
- **Brand Voice:** concise and action-led. Examples: “Shape the scene.” and “Open a place to begin.”
- **Wordmark & Logo:** Nyxstudio rendered as a compact bold wordmark with a small offset square mark in the loading shell; existing supplied icon remains the application icon.
- **Signature Brand Color:** a black-to-white gradient from near-black (#050505) through charcoal and silver to white (#f7f7f7), with semantic colors reserved for status meaning.

## Implementation

- Replace visible product branding and web metadata with Nyxstudio while retaining Rust crate/module, DOM canvas, storage-key and compatibility identifiers that are technical contracts.
- Apply the monochrome palette in the shared egui engine theme and the web viewer shell.
- Add a lightweight animated Nyxstudio boot mark, black-to-white gradient shell/ambient edge, progress shimmer, panel transitions and reduced-motion fallback in `web/index.html`.
- Paint the actual editor tool controls (Select, Move, Scale and Rotate) with animated black-to-silver gradient selected states in both the mobile action pills and desktop ribbon, while leaving their egui hitboxes and Android touch routing unchanged.
- Extend the treatment to the shared control surfaces: inactive controls receive a restrained gradient base, hovered controls brighten smoothly, and all gradient fills use rounded geometry so the interface reads as one coherent soft-edged system.
- Keep Android viewport, safe-area, keyboard, touch and startup compatibility code unchanged.

## Responsive Start Page

The Start Page now uses a rounded animated gradient hero with first-class New, Open File, and Open Folder actions. Desktop keeps the navigation rail and spacious multi-column grids; narrow layouts use a scroll-first flow, touch-safe actions, and balanced responsive cards. Existing template, cloud, recent-file, account, search, jump, and navigation dispatch is preserved.
