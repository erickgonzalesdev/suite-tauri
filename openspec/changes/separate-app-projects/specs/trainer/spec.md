# Spec Delta

## ADDED Requirements

### Requirement: Trainer has its own development session
Starting a trainer development session SHALL open the trainer window alone. The session SHALL talk to the trainer backend and SHALL keep trainer data on this machine.

#### Scenario: Start trainer for development
- **WHEN** a person starts a trainer development session
- **THEN** the window shows trainer and no other app
