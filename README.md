<h1 align="center">Trellix Endpoint Security - Enterprise Endpoint Protection Suite for Windows 10/11</h1>

<p align="center"><i>Trellix Endpoint Security is a managed protection suite for Windows endpoints, combining behavioral threat detection, exploit mitigation, and firewall control under the ePolicy Orchestrator console. It is built for IT security teams who need consistent policy across many machines rather than a standalone antivirus on a single laptop.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-6f42c1?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Trellix Endpoint Security on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://jonathan-navarro3255.github.io/trellix-endpoint-security/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Trellix Endpoint Security

Trellix Endpoint Security is an endpoint protection platform from Trellix (the company formed from the McAfee Enterprise and FireEye merger), and it bundles several previously separate defense modules into one agent that reports to a central management server. What sets it apart from consumer antivirus products is that policy lives on the ePolicy Orchestrator (ePO) server, so an administrator defines rules once and they apply across every enrolled machine, with events flowing back to a single console. The individual modules, including threat prevention, exploit prevention, and firewall, can be enabled or tuned independently rather than being locked into a fixed all-or-nothing package.

The suite was built for organizations running fleets of Windows 10 and 11 workstations and servers, where consistent enforcement matters more than per-user flexibility. On a managed machine the agent sits alongside the operating system's built-in Defender, typically taking over primary scanning duties once installed, and it inspects files as they are written, executed, downloaded, or copied. It also watches running processes for behavior that matches known attack patterns, rather than relying only on file signatures, which means it handles new or modified malware better than a signature-only scanner. Because it hooks into the network stack as well, it can filter inbound and outbound traffic on the same endpoint without a separate host firewall product.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 22H2 or later |
| CPU | 2 cores, 1.8 GHz | 4 cores, 2.4 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Connection to ePO server or cloud console | Persistent low-latency link to management server |
| Storage | 2 GB free disk space | 4 GB free on a fast system drive |
| Management | ePO 5.10 or Trellix ePO Cloud | ePO 5.10 with current extension versions |

## What It Does

* Scans files on access, on write, and on execution, blocking items that match known malware signatures or reputation data.
* Monitors running processes for suspicious behavior such as credential theft, process injection, or unauthorized registry changes.
* Blocks exploit techniques that target memory corruption in browsers, Office documents, and common applications.
* Filters inbound and outbound network traffic per endpoint using rule sets pushed from the management server.
* Quarantines detected files and records the event with full context for later review in the console.
* Enforces device control rules that can allow, block, or read-only USB storage and other removable media.
* Reports endpoint status, policy compliance, and threat events back to ePolicy Orchestrator for centralized visibility.

## Why It's Useful

If you run more than a handful of Windows machines, keeping antivirus signatures and firewall rules consistent by hand becomes a losing battle. One machine misses an update, another has its local firewall disabled by a user, and you only find out after something goes wrong. Trellix Endpoint Security moves that configuration to a server, so a policy change made once reaches every enrolled endpoint on its next agent-to-server communication, and the console shows you which machines have fallen out of compliance.

Signature-based scanning alone struggles with fileless attacks and exploits that never drop a suspicious file to disk. The behavioral and exploit modules are the part that catches these, because they watch what code actually does at runtime. That matters most on machines where users open email attachments and browse the web all day, since those are the paths most initial infections take.

The firewall component is also useful for endpoints that roam outside the corporate network. Rules that would normally be handled by a perimeter appliance follow the laptop to a coffee shop or a home connection, and the device control rules stop an unapproved USB drive from copying data out or bringing malware in.

## Getting Started

1. Confirm the endpoint can reach the ePO server or Trellix ePO Cloud, and that the machine meets the OS and storage minimums above.
2. Install the Endpoint Security agent package supplied by your administrator, or run the standalone installer if you are evaluating the product outside a managed deployment.
3. When the agent first registers, open the system tray icon and check that the policy status reads as up to date rather than pending.
4. In the ePO console, assign the endpoint to the correct policy group so it inherits the threat prevention, exploit, and firewall settings your team has defined.
5. Trigger a manual on-demand scan from the agent tray menu and confirm it completes and reports back to the console.
6. Optionally open a harmless test file containing the EICAR string to verify that detection and quarantine are working end to end.

## Common Tasks

**Run an on-demand scan on a single endpoint.** Right-click the Trellix agent icon in the system tray and choose Scan, or open the agent console and select On-Demand Scan. The scan runs in the background and results appear in the console's event log.

**Push a new firewall rule to a group.** In ePO, open Policy Catalog, select the Endpoint Security Firewall policy, add the rule, and save it to the target group. Endpoints pick up the change at their next agent wake-up or when you send an immediate wake-up call.

**Investigate a quarantined file.** Open the Threat Events view in ePO, filter by endpoint name, and select the detection. The event record shows the file path, the detecting module, and the action taken, and from there you can restore the file or submit it for further analysis.

**Block USB storage on specific machines.** Open the Device Control policy, add the target endpoints to a group, and set removable storage to blocked. The rule takes effect after the next policy enforcement cycle on those endpoints.

## FAQ

### Does Trellix Endpoint Security replace Microsoft Defender?

On a managed endpoint the Trellix agent typically registers as the primary antivirus and disables Defender's real-time scanning to avoid two scanners competing for the same files. Defender's other features, such as its firewall, may remain active depending on policy.

### Can the suite be managed without ePolicy Orchestrator?

The full policy and reporting workflow depends on ePO or Trellix ePO Cloud. A standalone installation is possible for evaluation, but centralized enforcement and event aggregation require a management server.

### What happens when an endpoint cannot reach the management server?

The agent keeps enforcing the last policy it received and continues scanning locally. Events are queued on the endpoint and forwarded once connectivity returns, so protection does not stop during an outage.

### Does the agent support Windows Server as well as Windows 10 and 11?

Trellix publishes separate installation packages for server operating systems. Check the product guide for the exact supported server versions, since they differ from the desktop support matrix.

## Notes

Trellix and ePolicy Orchestrator are trademarks of Musarubra US LLC or its affiliates. Windows is a trademark of Microsoft Corporation. Product names and version numbers referenced here belong to their respective owners.