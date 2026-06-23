# 🚀 Asynchronous P2P TUI Chat Engine

A high-performance, lightweight, peer-to-peer (P2P) terminal-based chat application built from scratch in **Rust**. This engine utilizes `tokio` for non-blocking asynchronous networking and `ratatui` for an interactive, responsive Text User Interface (TUI). 

It features automated local node discovery via UDP broadcast beacons alongside manual global connection routing over TCP.

---

## ⚡ Features

* **True P2P Architecture:** Completely decentralized; no central servers or third-party databases required.
* **Dual-Layer Connection Protocols:**
  * **Automated LAN Discovery:** Background UDP radar loops silently broadcast and listen for local Wi-Fi peers, linking them automatically.
  * **Manual WAN Routing:** Built-in command interpreter handles explicit global dialing over the internet.
* **3-Pane Fixed Dashboard layout:** Designed with `ratatui` to feature a pinned persistent Command Guide at the top, a dynamic live scrollable Chat Room Feed in the center, and an interactive Input Box at the base.
* **Async Event Pipeline:** Driven entirely by cross-thread asynchronous channels (`tokio::sync::mpsc`) ensuring zero interface lag during heavy concurrent network I/O.

---

## 🛠️ Architecture Overview

```text
       ┌──────────────────────────────────────────────────┐
       │             Interactive TUI Layer                │
       │  (System Guide / Chat Room Feed / Input Box)     │
       └────────────────────────┬─────────────────────────┘
                                │
                   AppEvent     │    to_ui_rx
                 (mpsc::tx)     │   (mpsc::rx)
                                ▼
       ┌──────────────────────────────────────────────────┐
       │          Central Core Async Processor            │
       │            (Tokio Multiplexer Loop)              │
       └────┬───────────────────┬────────────────────┬────┘
            │                   │                    │
            ▼                   ▼                    ▼
   ┌─────────────────┐ ┌──────────────────┐ ┌──────────────────┐
   │   Discovery     │ │    Connection    │ │    Connection    │
   │  (UDP Radar)    │ │   (TCP Server)   │ │   (TCP Client)   │
   │  Local Beacons  │ │ Listen Port 9000 │ │  Outbound Dial   │
   └─────────────────┘ └──────────────────┘ └──────────────────┘