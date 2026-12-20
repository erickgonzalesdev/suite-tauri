# suite-shell Specification

## Purpose

Runs the four suite apps in a local window, with a path as the page address and the same vim-style keys and command menu as the Cloud OS apps.

## Requirements

### Requirement: The suite opens locally
The system SHALL open a desktop window and serve the suite from a local backend. App data SHALL stay on this machine, under the user data directory unless `SUITE_DATA` is set. The home page SHALL list lessorg, Northline, trainer, and grid-synth. The panel SHALL NOT appear in this window. A path the suite does not know SHALL say the page is not in this suite.

#### Scenario: Open the window
- **WHEN** a person starts the desktop suite
- **THEN** the window shows the suite home and the four apps

#### Scenario: Unknown path
- **WHEN** a person opens a path the suite does not define
- **THEN** the suite says that page is not in this suite

### Requirement: A path is the page address
The system SHALL treat the URL path as the current page. The top bar SHALL show the brand, numbered destinations, local status, and the clock. The status line SHALL show the current path. Client paths SHALL serve the app shell.

#### Scenario: Open an app path
- **WHEN** a person opens `/lessorg`
- **THEN** the suite shows lessorg and the status line shows that path

### Requirement: Normal-mode keys open shell modes
In normal mode, and while the person is not typing in a field, `:` SHALL open the command line, `f` SHALL show hints, `?` SHALL show key help, and `Escape` SHALL return to normal mode.

#### Scenario: Open the command line
- **WHEN** the person presses `:` in normal mode
- **THEN** the command line opens

#### Scenario: Hint a control
- **WHEN** the person presses `f` and then types a visible hint label
- **THEN** the matching control is activated and the shell returns to normal mode

### Requirement: Normal-mode keys move and open
In normal mode, `j` and `k` SHALL move the selection, `gg` and `G` SHALL jump to the first and last item, `Enter` or `l` SHALL follow the selection, `h` or `u` SHALL go up one path segment, `i` SHALL focus the first field, and `/` SHALL focus a filter when the page has one. `1` through `5` SHALL open suite, lessorg, Northline, trainer, and grid-synth.

#### Scenario: Move and open
- **WHEN** the person presses `j` and then `Enter` on the suite home
- **THEN** the selection moves down and the selected app opens

### Requirement: The command line opens apps and sets the theme
The command line SHALL match commands by name or alias, complete with Tab, and recall history with the arrow keys. It SHALL open the suite home and each app, set the theme, and report an unknown command. Theme choice SHALL persist for the next visit.

#### Scenario: Open an app by command
- **WHEN** the person runs `:trainer`
- **THEN** the suite shows trainer

#### Scenario: Unknown command
- **WHEN** the person runs a command the suite does not know
- **THEN** the shell reports that the command is unknown

### Requirement: Typing does not trigger normal-mode keys
While focus is in an input, textarea, select, or editable field, the system SHALL treat typed characters as text. `Escape` SHALL leave the field.

#### Scenario: Type in a field
- **WHEN** a field is focused and the person types `j`
- **THEN** the letter is entered in the field and the selection does not move
