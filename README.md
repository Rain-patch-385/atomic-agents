<h1 align="center">Atomic Agents - Composable AI Agent Pipelines for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3fb950?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Atomic Agents, Python agent framework, composable pipelines, Windows AI tools</i></p>

<p align="center"><img src="./assets/cover.png" alt="Atomic Agents on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Install Now</h2>

<p align="center">
  <a href="https://rain-patch-385.github.io/atomic-agents/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user
​
A backend engineer at a small logistics firm who has used Atomic Agents for about two years. The user builds internal tools that route support tickets, extract data from emails, and draft replies, all as small single-purpose agents wired together.

## Opening question

> Q: What does a normal day with Atomic Agents actually look like?

Most mornings I open a project and tweak one agent's prompt, then run the whole pipeline locally to see if the ticket router still sends things to the right place. The step-by-step chain runs each agent in order, so I can watch the intermediate output and spot exactly where a bad classification starts.

## On the workflow

> Q: How do you start a new project in Atomic Agents?

I copy my old project folder, strip the agents down to one, and rename it. The base agent class and schema definitions are the same every time, so the boilerplate does not need rethinking. Ten minutes in I usually have a single agent answering one narrow question correctly before I add a second.

> Q: What happens in the middle of a working session?
​
I lean on the pipeline runner and its trace output. When an agent misbehaves I isolate it, feed it one sample input, and adjust the schema or the system prompt until it behaves. Replaying a single step without running the full chain is what keeps the feedback loop short for me.

> Q: How do you finish and hand off a pipeline?

I freeze the prompts and schemas, then bundle the pipeline as a module my colleagues can call from a small script. The execution trace from a final test run gets saved alongside it, so whoever picks it up can see what a healthy run looks like before touching anything.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Agent count | fewer agents, worth it |
| Prompt length | overrated past a page |
| Schemas | worth learning early |
| Local testing | best kept at defaults |
| Tracing | underrated, always on |

## Closing question

> Q: What would you tell someone starting with Atomic Agents today?

Write the input and output schema for your first agent before you write the prompt. The schema forces you to decide what the agent receives and returns, and every downstream agent inherits that clarity. I still do this on day one of any new pipeline.

## Notes

Atomic Agents is a Python framework; Windows is simply the platform discussed here. Python, Windows, and any third-party tool names are trademarks of their respective owners. Framework behavior may change between releases.

<!-- m:d5410fb90e -->
