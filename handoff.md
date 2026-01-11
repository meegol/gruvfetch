# Handoff: GruvFetch Project

This document provides context for continuing the development of **GruvFetch**, a graphical system information tool built with Rust and the `egui` framework.

## Project Vision
- **Aesthetic**: Gruvbox color palette with minimal, glassmorphic UI.
- **Goal**: A lightweight GUI alternative to `neofetch` that shows real-time system stats (CPU, RAM, OS info).
- **Platform**: Targeted at Arch Linux.

## Current Progress
- [x] Project initialized with `cargo init`.
- [x] Directory ready at `/home/migol/projects/GruvFetch`.
- [ ] Dependencies need to be added to `Cargo.toml`.
- [ ] UI layout and system info logic need implementation.

## Tech Stack
- **GUI**: `eframe` (egui)
- **System Info**: `sysinfo`
- **Context**: `whoami` for username/hostname.

## Recommended Next Steps
1. **Update `Cargo.toml`**:
   ```toml
   [dependencies]
   eframe = "0.28"
   sysinfo = "0.31"
   whoami = "1.5"
   chrono = "0.4"
   ```
2. **Implement UI**: Create a two-panel layout:
   - **Left**: Stylized Arch Linux logo (ASCII or minimalist SVG).
   - **Right**: System stats (OS, Kernel, Uptime, Memory bar, CPU bar).
3. **Styling**: Use Gruvbox colors:
   - Background: `#282828`
   - Foreground/Text: `#ebdbb2`
   - Primary Accent (Red): `#fb4934`
   - Highlights (Yellow): `#fabd2f`

## Reference Project
The user recently completed **Gruvodoro**, a Pomodoro timer using the same stack. You can refer to its structure in `/home/migol/projects/Gruvodoro` for styling cues and setup.
