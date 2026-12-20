# Spec Delta

## MODIFIED Requirements

### Requirement: The command line opens apps and sets the theme
The command line SHALL match commands by name or alias, complete with Tab, and move the highlighted match with the up and down arrow keys. Moving the highlight SHALL put that command name in the command line. It SHALL open the suite home and each app, set the theme, and report an unknown command. Theme choice SHALL persist for the next visit.

#### Scenario: Open an app by command
- **WHEN** the person runs `:trainer`
- **THEN** the suite shows trainer

#### Scenario: Unknown command
- **WHEN** the person runs a command the suite does not know
- **THEN** the shell reports that the command is unknown

#### Scenario: Move down the command list
- **WHEN** the command bar is open with more than one match and the person presses Down
- **THEN** the next match is highlighted and its name is in the command line

#### Scenario: Move up the command list
- **WHEN** a match below the first is highlighted and the person presses Up
- **THEN** the previous match is highlighted and its name is in the command line
