<h1 align="center">Fortinet Forticlient VPN - Remote Access Client on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-4c9a2a?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Fortinet Forticlient VPN - SSL VPN client, IPsec tunnel, corporate remote access, Windows endpoint</i></p>

<p align="center"><img src="./assets/cover.png" alt="Fortinet Forticlient VPN on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Quick Setup for Windows</h2>
​
<p align="center">
  <a href="https://techriv3rapp1991.github.io/fortinet-forticlient-vpn/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user
​
A field service engineer at a manufacturing firm who has used FortiClient VPN for six years to reach plant networks, SCADA dashboards, and internal ticketing from laptops, hotel rooms, and client sites.

## Opening question
​
> Q: What does FortiClient VPN look like on a normal working day?

The tray icon is the first thing the engineer checks after boot. Launch FortiClient, confirm the saved tunnel profile points at the right gateway, hit Connect, and wait for the SSL VPN to come up. After that the internal jump host and plant dashboards behave like local machines. It is a tool you forget about once it works.

## On the workflow

> Q: How do you start a session?

Pick the saved connection profile from the VPN name dropdown, check that the gateway address matches the site being visited, and enter the token plus password. The engineer keeps separate profiles per plant rather than editing one, and the profile remembers the username so only the token changes each morning.

> Q: What happens in the middle of a shift?

The engineer watches the FortiClient status window for tunnel state. If the connection drops on a bad hotel network, the client reconnects on its own, but only after confirming the session is genuinely down and not just idle. Keeping the dashboard tab open with a heartbeat ping makes drops obvious before a ticket goes stale.

> Q: How do you wrap up when the work is done?

Disconnect the tunnel from the FortiClient window instead of just closing the laptop. The engineer logs the session end in the ticket and checks the connection log tab for the disconnect reason. A clean disconnect avoids the gateway holding a stale session that blocks the next login attempt.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Split tunnel | best kept at policy defaults |
| Reconnect | worth trusting, rarely needs tweaking |
| Saved profiles | worth learning early |
| Token prompts | overrated, use the app |
| Connection log | read it before calling support |

## Closing question

> Q: What would you tell someone starting with Fortinet Forticlient VPN today?

Create one saved profile per gateway on day one and never edit it in a hurry. The engineer also recommends enabling the client to start with Windows and pinning the status window, so tunnel state is visible before the first ticket of the day is opened.
​
## Notes

FortiClient is a trademark of Fortinet, Inc. This page is an independent write up about the Windows client and is not affiliated with or endorsed by Fortinet. Behaviour of any VPN client depends on the gateway configuration applied by the organisation.

<!-- m:77e7b42591 -->

