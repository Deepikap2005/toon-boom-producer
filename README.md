<h1 align="center">Toon Boom Producer - Studio Scene Assembly and Shot Tracking on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ff8c00?style=flat" alt="Release 2026"></p>
​
<p align="center"><i>Toon Boom Producer - animation production management, scene assembly, shot tracking, project browser</i></p>

<p align="center"><img src="./assets/cover.png" alt="Toon Boom Producer on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 PowerShell Setup Button</h2>

<p align="center">
  <a href="https://deepikap2005.github.io/toon-boom-producer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a per-episode timing overview in the Project Browser that lists shot duration, assigned panels, and delivery status in a single sortable column set.
* Fixed an issue where renaming a scene inside the Project Browser left stale paths in the assembly list until the project was reopened.
* Improved the speed of loading large series projects with more than 400 scenes by caching the asset index between sessions.
* Added import of EDL and CSV shot lists from editorial so timing changes can be applied to a sequence without manual re-entry.
* Removed the legacy Send to Harmony command from the Scene menu, since export now runs through the Export Shot List workflow.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Episode timing overview, EDL and CSV shot import, faster project load |
| 2026.1 | 2025-11-19 | Asset index caching, delivery status column, scene rename fixes |
| 2025.4 | 2025-08-27 | Shot list export presets, panel assignment bulk edit, thumbnail refresh |
| 2025.3 | 2025-05-14 | Series browser filters, timing conflict warnings, project archive repair |
| 2025.2 | 2025-02-06 | Scene assembly grouping, timing lock per shot, browser search rewrite |

## Core features

* Centralized Project Browser that tracks scenes, shots, assets, and timing across a full series or feature.
* Scene assembly lists that order shots for an episode and link each entry to its working scene file.
* Shot management tools for assigning panels, marking delivery status, and reviewing duration against target runtime.
* Timing tracking that flags conflicts when a shot changes length after panels or audio have been attached.
* Series level search and filters across episodes, sequences, and asset names.
* Import and export of shot lists in CSV and text formats for editorial and scheduling handoff.
* Project archive tools for backing up and repairing a series database on Windows.
* Read only review mode for supervisors who need to inspect assembly and timing without editing.

## Migration from previous versions

Version 2026.2 reads project databases created in 2025.x without conversion, but it writes them in the newer schema, so a 2025.x build cannot open a project after 2026.2 has saved it. The Send to Harmony command is gone from the Scene menu; existing shot list exports are unaffected, and any custom workflow that relied on that command should move to Export Shot List. Timing lock settings now live per shot rather than per scene, so previously locked scenes will show as unlocked until you set the lock again.
​
Before upgrading, close Producer, copy the series folder and its .tbp project database to a backup location, and keep the 2025.x installer on hand for rollback. Install 2026.2 over the existing version, then open each series once and confirm the Project Browser lists all episodes and shots. User preferences carry over automatically, and if a project was stored in a custom location, use File, Open Series to re-point Producer at the restored database.

## FAQ
​
### Can I open a 2025 project in 2026.2 and still go back?

You can open it, but the first save upgrades the database. After that, 2025.x cannot read it, so keep a backup copy of the original series folder before opening.

### Where did the Send to Harmony command go?
​
It was removed in 2026.2. Use File, Export Shot List instead, which writes the same shot and timing data plus delivery status.

### Does the Project Browser support projects split across multiple drives?

Yes, as long as each scene path resolves on the current machine. Producer stores absolute paths, so moving a series to a different drive letter requires re-pointing the series root in File, Open Series.

### How do I apply timing changes from editorial?

Export the shot list as EDL or CSV from editorial, then use File, Import Shot List and map the columns. Producer updates durations on matching shots and raises a warning where a locked timing value would change.

## Notes

Toon Boom and Harmony are trademarks of Toon Boom Animation Inc. Producer is distributed by the studio and is not affiliated with Toon Boom Animation Inc. Feature names and file formats referenced above belong to their respective owners on Windows 10 and Windows 11.

<!-- m:9a4c35a6d9 -->
