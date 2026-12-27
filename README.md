<h1 align="center">Output Portal Desktop 2 - Scheduled Report Routing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-e11d48?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Output Portal Desktop 2 - POS report routing, branch printing, dashboard delivery, scheduled exports</i></p>

<p align="center"><img src="./assets/cover.png" alt="Output Portal Desktop 2 on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Setup and Launch</h2>

<p align="center">
  <a href="https://gomeshendra293.github.io/output-portal-desktop-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A retail systems administrator for a 40-branch chain, running Output Portal Desktop 2 for about three years. Daily work is routing end-of-day POS summaries and ERP stock reports to branch printers before opening, plus pushing sales dashboards to store managers.
​
## Opening question

> Q: What does a normal morning with Output Portal Desktop 2 actually look like for you?

The first thing I check is the Run Log from overnight. If a branch printer was offline at 6am, the job shows as queued rather than failed, and I can re-release it from the same panel with one click. Most mornings it is clean, and I am done in five minutes.

## On the workflow

> Q: How do you start a new routing job?

I open the Route Builder and pick the report source first, then the destination group. The trick is defining branch groups before you build routes, not after. I have a group per region, and the builder handles the rest. Setting the schedule window is the last step, never the first.
​
> Q: What usually goes wrong mid-session and how do you handle it?

Printer mapping, almost always. When a store swaps hardware, the destination path breaks silently until the Run Log flags it. I keep the Device Map panel open during any rollout week and reassign the new printer to the existing route. Rebuilding the route from scratch wastes time.

> Q: How do you finish and deliver a set of reports?

I use the Delivery Check before publishing any schedule. It lists every destination that has not received a test job in the last cycle. Once that is clean, I export the schedule set as a configuration file so the other admin can import it. Versioning the file by date saves arguments later.
​
## Hot takes

| Topic | Hot take |
| --- | --- |
| Run Log | check it before anything else |
| Branch groups | worth setting up early |
| Test jobs | underrated, run them weekly |
| Email delivery | best kept as a fallback |
| Schedule windows | tighter is better |


## Closing question

> Q: What would you tell someone starting with Output Portal Desktop 2 today?

Set your branch groups and device map before you build a single route. Nearly every headache I have seen traces back to a messy destination structure. Fixing it early takes an afternoon. Fixing it after fifty schedules exist takes a month.

## Notes

Output Portal Desktop 2 is a product of its respective vendor. Windows is a trademark of Microsoft Corporation. Product names and screens mentioned here belong to their owners. This page is an independent user account, not official documentation.

<!-- m:0dc9a31e18 -->

