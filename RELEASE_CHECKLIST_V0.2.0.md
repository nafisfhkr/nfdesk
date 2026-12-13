# v0.2.0 release gate

This checklist is for the release owner. A pull request does not mark these checks complete.

- [ ] Windows CI passes `npm ci`, TypeScript/Vite production build, Rust tests, and Clippy.
- [ ] Build and launch the Windows installer on a clean Windows 10/11 x64 machine.
- [ ] Upgrade from v0.1.1 using a sample Vault; verify backup/recovery for imported task checklists. Legacy Daily Notes and preference migration are not implemented and must be decided before release.
- [ ] Exercise timer recovery through app restart, system sleep/wake, pause/resume, and completion; verify one JSONL record per session.
- [ ] Check tray, global shortcut, autostart, Planner hide/show, Companion recreation, multi-monitor placement/scaling, transparency, and keyboard-only use.
- [ ] Measure startup, idle CPU, animation CPU, and memory on a Windows production build.
- [ ] Review documentation, attach release notes, build installers, then tag and publish only after the gate is green.
