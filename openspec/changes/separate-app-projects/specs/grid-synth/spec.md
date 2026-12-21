# Spec Delta

## ADDED Requirements

### Requirement: Grid-synth has its own development session
Starting a grid-synth development session SHALL open the grid-synth window alone. The session SHALL talk to the grid-synth backend and SHALL keep grid-synth data on this machine.

#### Scenario: Start grid-synth for development
- **WHEN** a person starts a grid-synth development session
- **THEN** the window shows grid-synth and no other app
