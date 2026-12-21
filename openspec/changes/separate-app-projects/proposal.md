# Proposal

## Why

lessorg, Northline, trainer, and grid-synth already open as separate windows, but they are still one project. A person who wants to change and try one app has to start that shared project, and a live development session is wired to one interface server and lessorg's backend.

## What Changes

- lessorg, Northline, trainer, and grid-synth each become their own desktop project in this repository.
- Starting a development session for one app opens that app alone. The session reloads that app when its interface or program changes.
- Two apps can have development sessions at the same time. Each session stays with its own app.
- The shared shell, interface pieces, license check, and local storage stay shared.
- Install packages, a suite package, and separate git repositories stay for later.
- Each app keeps its own window, backend, data, keys, and command line.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `suite-shell`: Each app is its own project. A development session starts one app, and a second app can have its own session.
- `grid-synth`: A grid-synth development session opens grid-synth alone.
- `lessorg`: A lessorg development session opens lessorg alone.
- `northline`: A Northline development session opens Northline alone.
- `trainer`: A trainer development session opens trainer alone.

## Impact

- The desktop entry points, each app's interface server, and the backend each session talks to.
- NixOS testing, where a person starts one app's development session and can start another beside it.
- `separate-desktop-apps` and `command-bar-arrow-selection` are implemented and not yet archived. This change keeps each app's separate window, data, and arrow highlighting.
