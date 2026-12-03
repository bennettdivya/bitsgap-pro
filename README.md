<h1 align="center">Bitsgap Pro - Crypto Trading Automation for Windows 10/11</h1>

<p align="center"><i>Bitsgap Pro is a desktop crypto trading automation platform that connects to multiple exchanges and runs grid, DCA and rebalancing strategies from one window. It is aimed at retail traders who hold accounts on more than one exchange and want their bots to keep working without sitting in front of a browser tab all day.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-e11d48?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Bitsgap Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://bennettdivya.github.io/bitsgap-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Bitsgap Pro

Bitsgap Pro is a crypto trading automation platform from Bitsgap, a company that has offered exchange-connected trading tools since 2018. Unlike exchange-native bots, which only work inside the exchange that hosts them, it connects several exchanges under one interface, so a trader can run the same kind of strategy across accounts without relearning each venue's tooling. Unlike generic scripting libraries, it ships ready-made strategy templates and a visual editor rather than requiring code.

The program was built for people who run several positions at once and need a single place to watch them. On Windows it installs as a normal desktop application, stores its workspace locally, and talks to exchange APIs over the network; the desktop build matters most for users who want their bots and alerts to run independently of a browser session. It sits comfortably next to a charting tool and an exchange's own web interface, and it does not require either to be open.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, version 1903 or later) | Windows 11 (64-bit, current release) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Stable broadband connection, 5 Mbps | Wired or stable Wi-Fi, 20 Mbps |
| Storage | 500 MB free space | 1 GB free on an SSD |
| Accounts | One exchange API key | Two or more exchange accounts with trade-enabled API keys |

## What It Does

* Connects to multiple crypto exchanges through API keys and keeps their balances visible in one portfolio view.
* Runs grid bots that place layered buy and sell orders inside a price range you define.
* Applies DCA bot templates that buy in steps as price falls and exit at a target average.
* Attaches trailing take-profit logic so a winning position keeps climbing until price turns.
* Rebalances a portfolio back to target percentages by selling overweight assets and buying underweight ones.
* Shows open orders, bot history and profit figures per exchange and per strategy.
* Sends desktop notifications when a bot fills an order, hits a stop or finishes its range.

## Why It's Useful

If you hold accounts on two or three exchanges, checking each one separately gets old fast. Bitsgap Pro pulls them into one portfolio screen, so you can see total exposure and open orders without logging into each site in turn. The difference is small on a quiet day and large on a volatile one, when you need to know what is actually running before you react.

Grid and DCA strategies are tedious to manage by hand. Placing twenty limit orders across a range, then adjusting them as price moves, is the kind of work that gets skipped or done late. A bot does it in the background, and the trailing take-profit logic means you are not guessing at an exit price in advance.

The rebalancing tool solves a quieter problem: portfolios drift. One coin runs up, its share of the account grows, and the allocation you intended is gone. Rebalancing back to your target percentages takes a few clicks here instead of a spreadsheet and a series of manual trades.

## Getting Started

1. Download the installer from the Bitsgap site and run it; Windows SmartScreen may ask you to confirm the publisher before the install completes.
2. Launch Bitsgap Pro and sign in with your Bitsgap account, or create one if you are new.
3. Open the Exchanges panel, choose your exchange, and paste an API key and secret created with trade permission enabled and withdrawal permission disabled.
4. Let the connection test finish, then confirm your balance appears in the portfolio view.
5. Create a grid bot on a pair you know well, set a narrow price range and a small order size, and start it in paper or live mode as your account allows.
6. Check the bot's order list after a few minutes to confirm it has placed its first layers.

## Common Tasks

**Start a grid bot on a familiar pair.** Open Bots > Create Bot, pick Grid, choose the exchange and pair, then drag the range sliders to set your upper and lower price. Set the number of grids and the order size, review the projected profit per grid, and press Start.

**Set up a DCA bot from a template.** Go to Bots > Create Bot and select DCA, then choose a template that matches your risk appetite. Adjust the safety order size and step percentage, set your take-profit target, and save before starting.

**Rebalance a drifting portfolio.** Open Portfolio > Rebalance, set target percentages for each asset, and review the suggested trades. Confirm to place the orders, and the screen updates each asset's share once they fill.

**Check why a bot stopped.** Open the Bots list, click the finished bot, and read its order history and log. The log shows whether it hit its stop, exhausted its range, or was stopped manually.

## FAQ

### Can I connect more than one exchange at the same time?
Yes. Add each exchange under the Exchanges panel with its own API key, and all connected accounts appear together in the portfolio and bot views.

### Does a bot keep running if I close the app?
Bots run on Bitsgap's servers once started, so closing the desktop app does not stop them. The app is where you create, monitor and stop them.

### What API permissions does it need?
Trade permission is required for bots to place orders. Withdrawal permission should stay disabled, since Bitsgap never needs to move funds off the exchange.

### Can I test a strategy before risking money?
Demo mode lets you run bots against simulated balances on supported exchanges. Use it to check that a range and order size behave the way you expect before switching to live.

## Notes

Bitsgap Pro is a product of Bitsgap. Windows is a trademark of Microsoft Corporation. Exchange names and logos belong to their respective owners. Trading crypto carries risk, and bot results depend on market conditions.