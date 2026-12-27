<h1 align="center">Cocos Creator AI Plus - Prompt to Game Script Extension on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ffa500?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Cocos Creator AI Plus - AI script generation, asset prompts, editor extension, game prototyping</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cocos Creator AI Plus on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Open the Setup Guide</h2>
​
<p align="center">
  <a href="https://sync-team-09.github.io/cocos-creator-ai-plus/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user
​
A indie gameplay programmer who has shipped three small mobile titles with Cocos Creator and has used Cocos Creator AI Plus for about eight months, mostly to draft TypeScript components and placeholder assets for prototypes.

## Opening question
​
> Q: What does a normal day with Cocos Creator AI Plus actually look like for you?

Most mornings start in the AI Prompt panel inside the Cocos Creator editor. The user types a rough description of a behavior, like a pickup that floats and respawns, then reviews the generated TypeScript before attaching it to a node. It is faster than writing boilerplate from scratch, but still needs a read-through.

## On the workflow

> Q: How do you usually start a new project with it?

The user opens the prompt panel first, before touching the scene. A short spec for the core loop goes in, then the extension generates a starter script and a few placeholder sprites through the asset generation flow. That gives a rough project skeleton in minutes, and everything stays in the normal Cocos Creator asset tree.
​
> Q: What does the middle of a session look like?

Middle sessions are mostly iteration. The user selects a component, opens the AI Prompt panel, and asks for a targeted rewrite, such as adding an event emitter or a cooldown timer. Diffs are reviewed in the editor before applying, and anything off gets rejected or edited by hand.

> Q: How do you wrap up and deliver work?

At the end of a session the user runs a quick pass with the prompt history to check what changed, then builds through Cocos Creator's normal build panel. The extension does not touch export, so the last step is unchanged: build, test on device, and commit the script files as usual.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Prompt length | Short prompts beat long ones |
| Asset generation | Fine for placeholders only |
| Regeneration | Cheaper than manual edits |
| Prompt history | Worth learning early |
| Code review | Non-negotiable, every time |

## Closing question

> Q: What would you tell someone starting with Cocos Creator AI Plus today?

Adopt one habit from day one: keep the prompt history panel open and read every generated diff before applying it. Treat the output as a draft from a fast junior, not as finished code. That single habit saves most of the rework later.

## Notes

Cocos Creator is a trademark of Xiamen Yaji Software. Cocos Creator AI Plus is an independent editor extension and is not affiliated with or endorsed by the Cocos team. Behavior and generated output depend on the extension version and the model configured by the user.

<!-- m:0908c48346 -->
