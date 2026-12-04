# Nyxstudio Android UI refresh

## Design

- **Design Movement:** Monochrome editorial interface with kinetic loading cues (chosen; the existing editor already has a technical tool-first structure).
- **Core Principles:** high-contrast hierarchy, compact touch-safe controls, quiet surfaces, and motion only where it communicates state.
- **Color Philosophy:** black and white make the Nyxstudio wordmark and 3D content feel intentional; layered grays separate panels without visual noise. Semantic warning/error colors remain only for status meaning.
- **Layout Paradigm:** a thin command rail around an uninterrupted central viewport, with mobile-safe overflow rather than dense card grids.
- **Signature Elements:** Nyxstudio wordmark with a clipped/offset feel, hairline separators, and a soft monochrome loading halo.
- **Interaction Philosophy:** controls respond with short contrast and elevation shifts; content stays still while the interface confirms actions.
- **Animation:** use compositor-friendly opacity/transform animations for the web boot state and progress/status surfaces; use egui's short global interaction animation and request repaint only while a boot/status animation is active. Respect `prefers-reduced-motion` in the web shell.
- **Typography System:** system sans for labels and headings; monospace for diagnostics, FPS and asset counts. Strong weight is reserved for the Nyxstudio wordmark and primary actions.
- **Brand Essence:** a focused browser editor for shaping Roblox worlds on desktop and Android; precise, stark, mobile-ready. Personality: focused, technical, cinematic.
- **Brand Voice:** concise and action-led. Examples: “Shape the scene.” and “Open a place to begin.”
- **Wordmark & Logo:** Nyxstudio rendered as a compact bold wordmark with a small offset square mark in the loading shell; existing supplied icon remains the application icon.
- **Signature Brand Color:** white (#ffffff) on near-black (#0b0b0c), with gray contrast steps rather than a decorative accent.

## Implementation

- Replace visible product branding and web metadata with Nyxstudio while retaining Rust crate/module, DOM canvas, storage-key and compatibility identifiers that are technical contracts.
- Apply the monochrome palette in the shared egui engine theme and the web viewer shell.
- Add a lightweight animated Nyxstudio boot mark, progress shimmer, panel transitions and reduced-motion fallback in `web/index.html`.
- Keep Android viewport, safe-area, keyboard, touch and startup compatibility code unchanged.
