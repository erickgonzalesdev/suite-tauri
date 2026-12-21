# Design

## Context

See proposal.md for motivation. The desktop suite starts one local backend and one window. The home page lists lessorg, Northline, trainer, and grid-synth, and every app stays in that window. Data lives in one suite directory. `command-bar-arrow-selection` is implemented and not archived.

## Goals / Non-Goals

**Goals:**

- Open each installed app as its own window, with its own backend and data.
- Let a person install one app or all four.
- Leave launching and window management to the operating system for now.

**Non-Goals:**

- A suite homepage, panel, compositor, or shell.
- Sync between a local app and the Cloud OS panel.
- Changing the editing behavior inside an app.

## Decisions

### One process per app

Starting grid-synth starts the grid-synth backend and the grid-synth window. The process serves only that app. The other apps are absent unless they are installed and started separately.

Alternative: keep one backend and open four windows. That still starts the whole suite for one app.

### Install one app or the full set

An individual install places one app where the operating system can start it. A full install places four separate apps. Each app has its own data directory under the user data directory. A later install adds one app and does not rewrite the others.

Alternative: one suite package that always contains every app. That cannot install grid-synth alone.

### No suite shell

There is no suite home and no numbered jump to another app. Each window keeps that app's keys and command line, including arrow highlighting. The window manager focuses, moves, and closes the windows.

Alternative: keep the current suite window as the full install. The user asked for separate apps in both the individual install and the full install.

### Existing suite data

On first start after this change, copy each app's existing suite data into that app's own directory when the new directory is empty. Leave the old directory in place so a rollback can still read it.

## Risks / Trade-offs

- [Four windows are easy to lose] → Each window title is the app name, and the operating system window list is the launcher for now.
- [Old suite data is in one directory] → Copy per app on first start, and keep the old directory.
- [A release license check still talks about the suite] → The app that starts performs the check and shows the reason in its own window.

## Migration Plan

Ship each app as its own startable program. Update the NixOS run instructions so a person can start one app. Roll back by restoring the previous suite build, which still reads the old data directory.
