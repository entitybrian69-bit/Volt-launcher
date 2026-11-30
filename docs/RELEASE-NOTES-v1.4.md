## Volt Launcher 1.4

This is the final build of Volt Launcher. The project continues as **Volt +**,
built by the same team with the same goal, and this release carries the handover
notice plus the new Discord invite.

### What changes

- **New Discord invite.** The notice, the sidebar button and the About page all
  point at the new server now: **discord.gg/cNhGmbjBzX**. One tap opens it in the
  Discord app when it is installed, or in your browser when it is not.
- **The handover notice** opens on launch: Volt Launcher is being retired, Volt +
  takes its place, and the new APK is published on the Discord. It is dismissible
  while the countdown is running, so you can keep playing normally until then.
- **The countdown is shared, not personal.** It runs on one clock for everyone and
  closes on **29 November 2026 at 5:00 PM Nepal time** — the same moment Volt +
  releases. Updating late means less time left, by design, so the switch happens
  on the same day for everybody.
- **When it closes,** the notice says the window has closed, Play opens the notice
  instead of the game, and the only way forward is the Discord link on it.
- **Nothing of yours is deleted.** Worlds, mods, settings, skins and screenshots
  all stay on your device. A device clock moved backwards does not reopen it: the
  launcher remembers the latest time it has seen.

### What is not in this build

This build is compiled from this repository alone. The 36 registry mods that
earlier releases wove in (JEI, Jade, VeinMiner, AppleSkin, WorldEdit and the rest)
came from an upstream registry and its mixin compiler, and both now answer 404 to
a public fetch. Everything built into the launcher itself — the built-in mod
catalog and the six official native mods — is present and unaffected.

### What to do

1. Join **discord.gg/cNhGmbjBzX** from the notice, or from the sidebar button.
2. On 29 November, download Volt + from the Discord announcement.
3. Install it and leave Volt Launcher behind.

### Notes

- Installing 1.4 over 1.2.2, 1.2.1 or any earlier build updates in place — same
  application id, same signing certificate, higher version code.
- Play Protect may still ask whether the APK is safe: it is a self-signed release,
  so tap **More details → Install anyway**. `SHA256SUMS.txt` on the release page
  lets you check the file you downloaded.
