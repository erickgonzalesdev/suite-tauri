# Tasks

## 1. One app per process

- [ ] 1.1 Start grid-synth, lessorg, Northline, and trainer as separate apps, each with its own backend and window, and verify starting one does not start the others
- [ ] 1.2 Serve only that app's pages from its process, and verify an unknown path says the page is not in this app
- [ ] 1.3 Keep each app's keys and command line, including arrow highlighting, and verify `:songs` works in the grid-synth window
- [ ] 1.4 Show a failed release license check in that app's window, and verify the health path reports the app unavailable
- [ ] 1.5 Add a test that one app process serves that app and rejects another app's API, and verify the test passes

## 2. Separate data

- [ ] 2.1 Give each app its own data directory, and verify a grid-synth save does not write lessorg data
- [ ] 2.2 Copy existing suite data into each app directory on first start when that directory is empty, and verify the old suite directory remains
- [ ] 2.3 Add a test for the per-app data copy, and verify the test passes

## 3. Install

- [ ] 3.1 Make an individual install place only the chosen app where the operating system can start it, and verify the other apps are absent
- [ ] 3.2 Make a full install place the four apps separately, with no suite home page, and verify each app starts on its own
- [ ] 3.3 Allow a later install to add another app, and verify the first app and its data stay in place
- [ ] 3.4 Document starting one app on NixOS, and verify the documented command opens that app

## 4. Integration

- [ ] 4.1 Run the suite tests and verify they pass
- [ ] 4.2 Start grid-synth alone and verify its window shows grid-synth with no suite home
- [ ] 4.3 Start lessorg beside it and verify both windows stay separate

## Workflow follow-up

- Archive `command-bar-arrow-selection` before archiving this change.
- Archive this change after review.
