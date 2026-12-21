# Spec Delta

## MODIFIED Requirements

### Requirement: The suite opens locally
Each installed app SHALL open as its own desktop application, with its own window, its own local backend, and its own data on this machine. An individual install SHALL place only the chosen app on the machine. A full install SHALL place lessorg, Northline, trainer, and grid-synth on the machine as separate apps. The desktop SHALL have no suite home page and no suite panel. The window manager and the operating system SHALL launch and manage those windows.

#### Scenario: Open the window
- **WHEN** a person starts an installed grid-synth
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

### Requirement: Another app can be installed later
A person SHALL be able to install another app later. Apps already installed SHALL stay installed, and each app SHALL keep its own data.

#### Scenario: Add lessorg after grid-synth
- **WHEN** grid-synth is installed and the person installs lessorg
- **THEN** lessorg can be started and grid-synth data is unchanged
