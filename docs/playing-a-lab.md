# Playing a lab

The whole loop, step by step.

## 1. Install

- Download the installer from the [releases page](https://github.com/jojin1709/bountylab/releases)
  (`BountyLab_x64-setup.exe` always points at the latest version).
- It installs the desktop app, the `bountylab` CLI (on your PATH) and the bundled labs.
- You need **Docker Desktop** running. The installer offers to install it; the app's
  **Setup check** tells you what is missing.

## 2. Pick a lab

```powershell
bountylab list            # every lab with difficulty, bugs and points
bountylab info paynest    # scope, rules, accounts, bug list
```

Or open the desktop app and click a card.

## 3. Start it

```powershell
bountylab start paynest   # builds, starts, prints URLs and scope
```

Or press **Start Lab** in the app. Every lab binds `127.0.0.1` only.

## 4. Attack it

Open the printed URL (for example `http://127.0.0.1:18081`) in a browser, or
through **Burp Suite** (proxy `127.0.0.1:8080`, scope `.*\.bountylab\.local`).

- Use the test accounts from `bountylab info <lab>`.
- Read the lab's scope page (its README is in the app's Scope tab).
- Look for the bug classes listed in the lab README.

## 5. Submit what you find

Each bug hides a flag. Submit it:

```powershell
bountylab submit paynest "FLAG{...}"
```

or use the app's **Flags** tab. A correct flag marks the bug found and awards
its points; wrong flags are rejected. Progress is stored in
`~/.bountylab/progress.json` (nothing is sent anywhere).

## 6. Stuck?

```powershell
bountylab hint paynest      # one hint at a time (never spoils everything)
bountylab solution paynest  # full writeup: only after all bugs, or --give-up
```

The app has the same Hints / Solution tabs.

## 7. Clean up

```powershell
bountylab stop paynest      # stop containers (data kept)
bountylab reset paynest     # wipe data and start fresh
```

Closing the desktop app stops running labs when the setting is on.

## Troubleshooting

| Symptom | Fix |
|---|---|
| `Docker is not available` | Start Docker Desktop and wait for the engine |
| Port already in use | `bountylab stop <other-lab>` or close the other program |
| Hostname URLs don't resolve | `bountylab hosts add` (asks for admin) |
| Lab won't build | `bountylab doctor`, then `bountylab logs <lab>` |
