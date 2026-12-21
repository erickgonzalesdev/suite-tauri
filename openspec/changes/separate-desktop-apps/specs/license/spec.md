# Spec Delta

## MODIFIED Requirements

### Requirement: A release without a valid license is refused
The system SHALL refuse normal use of the app that is starting when the license is enforced and the key or Keygen account is missing, rejected, or cannot be checked. The health path SHALL report that the app is unavailable. App API calls that require a license SHALL be refused. The license status path SHALL still report the reason.

#### Scenario: Missing license
- **WHEN** a release build of an app starts with no license key or Keygen account
- **THEN** the health path reports the app unavailable and that app's window shows the license reason instead of the app

#### Scenario: Status remains readable
- **WHEN** the license check has failed
- **THEN** a request for the license status still returns whether the app is allowed and why
