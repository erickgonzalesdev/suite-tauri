# Proposal

## Why

The desktop suite opens one window with a home page and all four apps. A person who wants grid-synth still installs and starts the whole suite.

## What Changes

- **BREAKING** The suite home page and the shared suite window go away for now.
- Each app opens as its own application, with its own window, its own local backend, and its own data.
- An individual install puts only the chosen app on the machine. A full install puts lessorg, Northline, trainer, and grid-synth on the machine as separate apps.
- The window manager and the operating system launch and manage those windows. A compositor or desktop shell is left for later.
- Another app can be installed later without reinstalling the apps already there.
- Each app keeps its own vim-style keys and command line.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `suite-shell`: The desktop no longer opens one suite window. Each installed app opens separately, and an individual install does not start the other apps.
- `license`: A release check applies to the app that is starting. A failed check shows the license reason in that app's window.
- `grid-synth`: Starting grid-synth opens grid-synth alone and keeps grid-synth data on this machine.
- `lessorg`: Starting lessorg opens lessorg alone and keeps lessorg data on this machine.
- `northline`: Starting Northline opens Northline alone and keeps Northline data on this machine.
- `trainer`: Starting trainer opens trainer alone and keeps trainer data on this machine.

## Impact

- The desktop entry point, the local backend, and the interface each app serves.
- Local data directories, which become per app.
- NixOS testing, where each app is started on its own.
- `command-bar-arrow-selection` is implemented and not yet archived. Each app keeps arrow highlighting in its own command line.
