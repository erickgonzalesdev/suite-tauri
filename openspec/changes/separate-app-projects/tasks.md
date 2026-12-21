# Tasks

## 1. Separate app projects

- [ ] 1.1 Create a lessorg, Northline, trainer, and grid-synth project, each with its own interface and desktop program, and verify each project folder contains that app's start files
- [ ] 1.2 Point each project's development session at that app's own interface port and backend port, and verify the four interface ports and the four backend ports are all different
- [ ] 1.3 Keep the shell, interface pieces, license check, and storage shared, and verify each app project uses those shared pieces
- [ ] 1.4 Remove the single suite project as the way to start an app, and verify starting an app no longer requires choosing it from the shared project
- [ ] 1.5 Add a test that each app backend serves that app and rejects another app's API, and verify the test passes

## 2. Development sessions

- [ ] 2.1 Make `npm run tauri dev` in the grid-synth project open grid-synth alone, and verify the window shows grid-synth and the other apps do not start
- [ ] 2.2 Do the same for lessorg, Northline, and trainer, and verify each session opens only that app and talks to that app's backend
- [ ] 2.3 Reload the open app when its interface changes, and verify a grid-synth interface change appears in the grid-synth window
- [ ] 2.4 Run a grid-synth session and a lessorg session together, and verify both windows stay open and each shows its own app
- [ ] 2.5 Document `npm run tauri dev` for each app on NixOS, and verify each documented command opens that app

## 3. Integration

- [ ] 3.1 Run the suite tests and verify they pass
- [ ] 3.2 Start each app's development session and verify its window shows that app with no suite home
- [ ] 3.3 Start grid-synth and lessorg development sessions together and verify the two windows stay separate

## Workflow follow-up

- Archive `command-bar-arrow-selection` and `separate-desktop-apps` before archiving this change.
- Archive this change after review.
