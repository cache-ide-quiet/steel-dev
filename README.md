<h1 align="center">Steel Dev - Desktop Development Toolchain on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-e11d48?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><i>Steel Dev, Windows dev toolchain, project workspace, build panels, debug panels</i></p>

<p align="center"><img src="./assets/cover.png" alt="Steel Dev on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Windows Install Guide</h2>

<p align="center">
  <a href="https://cache-ide-quiet.github.io/steel-dev/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A contract firmware engineer who has shipped embedded work for small hardware shops for about a decade, and has run Steel Dev daily for the last eighteen months on everything from sensor boards to a small telemetry box.

## Opening question

> Q: What does a normal day in Steel Dev actually look like for you?

The workspace opens straight onto the project I left open, so the first thing I see is the build panel and whatever errors survived yesterday. I keep two build profiles side by side, a fast one for iterating and a heavier one for release, and I flip between them more than I open any other panel.

## On the workflow

> Q: How do you start a new project in Steel Dev?

I use the project wizard, pick the board template closest to the hardware, then strip out what I do not need. The nice part is that the build settings are already sane for the toolchain, so I spend ten minutes cutting things rather than an afternoon assembling them.

> Q: What does the middle of a session look like?

Lots of build, run, watch. I keep the debug panel docked on the right with the output console under it, hit rebuild, and watch the log scroll. When something breaks I set a breakpoint in the editor and step through it without leaving the window.

> Q: How do you finish and hand work off?

I switch to the release profile, run a clean build, and use the export option to package the output folder into a zip. If it is a client handoff I also export the project settings so they can open it later and get the same toolchain paths.
​
## Hot takes

| Topic | Hot take |
| --- | --- |
| Build profiles | worth setting up early |
| Debug panel | dock it right, never float it |
| Extensions | overrated in 2024 |
| Templates | best kept at defaults |
| Project layout | commit it, do not improvise |

## Closing question
​
> Q: What would you tell someone starting with Steel Dev today?

Set up a second build profile on day one, even if you only need one. Skip it and every rebuild runs the slow release path, and you will blame the tool for being sluggish when it is just your settings.

## Notes
​
Steel Dev is a product name used here for descriptive purposes. Windows is a trademark of Microsoft Corporation. Toolchain components referenced by name belong to their respective owners.

<!-- m:c7013dc656 -->

