<h1 align="center">Teleport - Certificate-Based Server Access Gateway for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-8957e5?style=flat" alt="Release 2026"></p>

<p align="center"><i>Teleport - SSH access gateway, session recording, audit logging, Windows host access</i></p>

<p align="center"><img src="./assets/cover.png" alt="Teleport on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Setup Button</h2>

<p align="center">
  <a href="https://hidayat-claudia.github.io/teleport/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Teleport

Teleport is an infrastructure access gateway from Gravitational that issues short-lived certificates for SSH, Windows Remote Desktop, and Kubernetes access. It records sessions and writes audit events for every connection, replacing static credentials and bastion hosts across server fleets.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 22H2 or later |
| CPU | 2 cores | 4 cores or more |
| RAM | 4 GB | 8 GB |
| Network | Outbound HTTPS to proxy on port 443 | Low-latency link to proxy, 10 Mbps |
| Storage | 500 MB for tsh and config | 2 GB for logs and recorded sessions |
| Cluster role | Teleport client (tsh) | Client plus Windows Desktop Access enrollment |

## Recipes

### Recipe 1: Install the tsh client and log in to a cluster

Get a working Teleport CLI session against your proxy.

1. Download the Windows tsh package from the Teleport downloads page and run the MSI.
2. Open PowerShell and run `tsh version` to confirm the binary is on PATH.
3. Run `tsh login --proxy=teleport.example.com:443 --user=alice`.
4. Complete the browser SSO prompt, then run `tsh status` to see your certificate expiry.

**Gotcha:** The default certificate lifetime is 12 hours; re-run `tsh login` before it expires or SSH attempts fail with an expired cert error.

### Recipe 2: Connect to a Linux host over SSH
​
Open an audited SSH session to a registered node.

1. Run `tsh ls` to list nodes your role grants access to.
2. Run `tsh ssh ubuntu@web-01` using the node's login and hostname.
3. Confirm the session banner shows the cluster and recorded status.
4. Type `exit` to close the session and flush the recording.

**Gotcha:** If the node does not appear in `tsh ls`, your role labels do not match the node's labels; check `tsh status` for granted roles.

### Recipe 3: Open an RDP session to a Windows host

Reach a Windows server through Desktop Access instead of a jump box.

1. Run `tsh rdp ls` to list Windows desktops your roles allow.
2. Run `tsh rdp connect win-dc-01` and leave the terminal open.
3. In the RDP client dialog, accept the generated localhost port and credentials.
4. Close the RDP window when done; the terminal session ends automatically.

**Gotcha:** Desktop Access requires the Windows host to be enrolled with a valid Teleport node token and a CA-trusted certificate, or the RDP handshake is rejected.

### Recipe 4: Record and review a session replay

Confirm that a session was captured and play it back.

1. Run `tsh ssh ubuntu@db-01` and execute a few commands.
2. Exit the session, then run `tsh recordings ls` to list captured sessions.
3. Run `tsh play <session-id>` to replay the recording in the terminal.
4. Use the arrow keys to scrub through the playback.

**Gotcha:** Session recording must be enabled in the cluster role; if `tsh recordings ls` is empty, the role has `record_session: false`.

### Recipe 5: Start a local proxy for browser access

Run a local proxy so a browser can reach the Teleport web UI on a custom port.

1. Run `tsh proxy web --port=3080` in PowerShell.
2. Open `https://localhost:3080` in your browser.
3. Sign in with the same SSO identity used for `tsh login`.
4. Press Ctrl+C in the terminal to stop the proxy.

**Gotcha:** The local proxy uses a self-signed certificate; accept the browser warning or import the Teleport CA into the Windows trust store.

### Recipe 6: Forward a remote port to a database

Tunnel a Postgres port from a remote node to your laptop.
​
1. Run `tsh db ls` to list databases your roles permit.
2. Run `tsh proxy db --port=5432 my-postgres` to start the tunnel.
3. Point your SQL client at `localhost:5432` with the database user from `tsh db login`.
4. Stop the tunnel with Ctrl+C when finished.

**Gotcha:** The database must be registered as a Teleport app or db resource; a raw TCP forward with `tsh ssh -L` bypasses database audit logging.

## FAQ

### How do I renew an expired tsh certificate without logging in again?

Run `tsh login` again with the same proxy and user flags. If your SSO session is still active in the browser, the certificate renews without a full re-authentication.

### Can Teleport record sessions on Windows hosts, not just Linux?

Yes, when Desktop Access is enabled for the Windows host. RDP sessions are recorded and stored in the same audit backend as SSH sessions, and you can replay them with `tsh play`.

### Where does tsh store its configuration and certificates on Windows?

Under `%USERPROFILE%\.tsh` by default, including the profile directory, known hosts, and the current certificate. Back it up if you rely on passwordless re-login.

### What is the difference between tsh and the Teleport web UI?
​
`tsh` is the command-line client for SSH, RDP, database, and app access. The web UI provides browser-based access to the same resources plus the audit log viewer and user management.

## Notes

Teleport is developed by Gravitational, Inc. Windows, PowerShell, and Remote Desktop are trademarks of Microsoft Corporation. Cluster configuration, role syntax, and client flags may change between Teleport major versions; consult the official documentation for your release.

<!-- m:70307e926b -->
