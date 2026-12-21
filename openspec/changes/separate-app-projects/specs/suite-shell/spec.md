# Spec Delta

## MODIFIED Requirements

### Requirement: The suite opens locally
Each app SHALL open as its own desktop application, with its own window, its own local backend, and its own data on this machine. The desktop SHALL have no suite home page and no suite panel. The window manager and the operating system SHALL launch and manage those windows. App data SHALL stay under the user data directory unless `SUITE_DATA` is set. A path the open app does not know SHALL say the page is not in this app.

#### Scenario: Open the window
- **WHEN** a person starts grid-synth
- **THEN** the grid-synth window opens and the other apps do not start

#### Scenario: Unknown path
- **WHEN** a person opens a path that app does not define
- **THEN** the app says that page is not in this app

### Requirement: A path is the page address
The system SHALL treat the URL path as the current page of the open app. The top bar SHALL show the app brand, that app's destinations, local status, and the clock. The status line SHALL show the current path. Client paths SHALL serve that app.

#### Scenario: Open an app path
- **WHEN** a person opens a path inside the lessorg window
- **THEN** lessorg shows that page and the status line shows that path

### Requirement: Normal-mode keys move and open
In normal mode, `j` and `k` SHALL move the selection, `gg` and `G` SHALL jump to the first and last item, `Enter` or `l` SHALL follow the selection, `h` or `u` SHALL go up one path segment, `i` SHALL focus the first field, and `/` SHALL focus a filter when the page has one. Number keys SHALL open the destinations of the open app.

#### Scenario: Move and open
- **WHEN** the person presses `j` and then `Enter` on a page with selectable rows
- **THEN** the selection moves down and the selected row opens

### Requirement: The command line opens apps and sets the theme
The command line SHALL match that app's commands by name or alias, complete with Tab, and move the highlighted match with the up and down arrow keys. Moving the highlight SHALL put that command name in the command line. It SHALL open that app's pages, set the theme, and report an unknown command. Theme choice SHALL persist for the next visit.

#### Scenario: Open an app by command
- **WHEN** grid-synth is open and the person runs `:songs`
- **THEN** grid-synth shows the songs page

#### Scenario: Unknown command
- **WHEN** the person runs a command the open app does not know
- **THEN** the shell reports that the command is unknown

#### Scenario: Move down the command list
- **WHEN** the command bar is open with more than one match and the person presses Down
- **THEN** the next match is highlighted and its name is in the command line

#### Scenario: Move up the command list
- **WHEN** a match below the first is highlighted and the person presses Up
- **THEN** the previous match is highlighted and its name is in the command line

## ADDED Requirements

### Requirement: A development session opens one app
A development session for one app SHALL open that app alone. The session SHALL reload that app when its interface or program changes.

#### Scenario: Start a grid-synth development session
- **WHEN** a person starts a development session for grid-synth
- **THEN** the grid-synth window opens and the other apps do not start

#### Scenario: Reload after an interface change
- **WHEN** a grid-synth development session is open and the grid-synth interface changes
- **THEN** the grid-synth window shows the change

### Requirement: Two apps can have development sessions together
A second app SHALL be able to have its own development session while the first session stays open. Each session SHALL show its own app.

#### Scenario: Two development sessions
- **WHEN** a grid-synth development session is open and a person starts a lessorg development session
- **THEN** both windows stay open and each window shows its own app
