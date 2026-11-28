## Volt Launcher 1.2.2

This is the final chapter of Volt Launcher. The project is not ending — it is
moving to **Volt +**, the direct continuation, built by the same team with the
same goal. This release adds the handover notice and a fixed clock that retires
this launcher on release day, so nobody is left guessing what happened.

### What changes

- **A notice on update.** Opening this build shows the handover: Volt Launcher
  is being retired, Volt + takes its place, and the new APK is published on our
  Discord. It is dismissible while the countdown is running and you can keep
  playing normally during that time.
- **The countdown is shared, not personal.** It does not start when you update.
  It runs on one clock for everyone, and it begins on **28 November 2026 at
  5:00 PM Nepal time**. Updating late means less time left on your copy — that
  is deliberate, so the switch happens on the same day for everybody.
- **Volt + releases on 29 November 2026 at 5:00 PM Nepal time.** At that same
  moment Volt Launcher stops working. The notice then says the window has
  closed, Play opens the notice instead of the game, and the only way forward is
  the Discord link on it.
- **One tap takes you to Discord.** The invite opens in the Discord app when it
  is installed, and in your browser when it is not.
- **Nothing of yours is deleted.** Worlds, mods, settings, skins and screenshots
  all stay on your device. If a device clock is moved backwards, the launcher
  still remembers the latest time it has seen, so setting the date back does not
  reopen it.

### What to do

1. Join the Discord from the notice, or from the button on the launcher's
   sidebar.
2. On 29 November, download Volt + from the Discord announcement.
3. Install it and leave Volt Launcher behind. Both can sit on the phone at the
   same time while you move over.

### Notes

- Installing 1.2.2 over 1.2.1, 1.2 or any earlier build updates in place — same
  application id, same signing certificate, higher version code.
- The countdown continues to the second while the notice is open. Ashwin, the
  release, and the shutdown are all 5:00 PM Nepal time (UTC+05:45).
- Play Protect may still ask whether the APK is safe: it is a self-signed
  release, so tap **More details → Install anyway**. `SHA256SUMS.txt` on the
  release page lets you check the file you downloaded.

### What is not in this build

This build is compiled from this repository alone. The 36 registry mods that
earlier releases wove in (JEI, Jade, VeinMiner, AppleSkin, WorldEdit and the
rest) came from an upstream registry repository and its mixin compiler, and both
of those now answer 404 to a public fetch — the weave job cannot fetch them, so
it is skipped instead of failing the build. Everything built into the launcher
itself — the built-in mod catalog and the six official native mods — is present
and unaffected.
