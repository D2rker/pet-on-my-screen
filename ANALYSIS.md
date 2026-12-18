# DesktopCat 0.5.0 for Windows x64

Reverse engineering of the installer supplied on 18 December 2026  ·  [Run the Rust pet](README.md)  ·  [File inventory](evidence/files.csv)  ·  [Command and event index](evidence/ipc.csv)

## Findings

**The program is a Rust desktop host with a web-based animation engine.** Tauri handles Windows integration. React and Phaser implement the pet, using a single large PNG sheet. All nine packaged web assets were recovered byte for byte. Mochi is the only complete character in the embedded web assets. It has 28 states, 133 unique frames and six interaction zones.

**Global input monitoring is present.** The native keyboard-press handler I traced reduces ordinary presses to `Key` and preserves `Escape` separately. The pet uses activity to play the typing animation. Mouse coordinates and button categories reach the interface. The inspected path and settings code show no typed-text log or upload. This is evidence about that path only.

**The original app has network features.** Automatic update checks can happen without opening Settings. Previews, trials, character downloads and checkout have separate triggers. The local Rust reconstruction omits all network features.

**Provenance remains unresolved.** Windows reported no Authenticode signature on the setup file or its main executable. The [publisher’s download page](https://desktopcat.com/download) listed version 0.5.0 dated 17 December 2026, but the retrieved page showed the macOS hash. The direct HTTPS check failed certificate validation and an interactive browser was unavailable. I could not match the Windows file to a publisher-provided checksum. Embedded script hashes establish internal consistency only.

## Scope and evidence

I unpacked the installer, decoded the NSIS headers, inspected Windows PE metadata and native instructions, recovered the bundled resources, formatted copies of the JavaScript and CSS, and traced calls across the JavaScript and native layers. I did not execute the original installer, app, DLLs or uninstaller. I did not upload the sample, import an external character, exercise account or purchase flows, or capture live traffic. There is no malware clearance or claim of complete native source recovery here.

All line numbers below use the [formatted main bundle](readable/assets/index-BC6UTIbd.js). Offsets beginning with `0x1e`, `0x1f` or `0xaa` in the text refer to raw file offsets in `desk_pet.exe`. Native instruction addresses use the preferred virtual base `0x140000000`. The [Rust project](src/main.rs) is a new implementation based on these observations.

| File | Size in bytes | SHA-256 |
|---|---:|---|
| Supplied installer | 24,978,291 | `bd6aff217c699e6330fcdfcb847aa5896cf6f54d05373f9b0126d93c81b519d3` |
| Extracted desk_pet.exe | 36,850,176 | `3bc57339d39d5ec73ebf20b2985959a5ee6def15fb4f5fc72f7d119b76de59b3` |
| Archived Mochi.exe 0.1.0 | 21,599,744 | `4b46db7642a9fc699cc0a6e435fde856e596b3a16c08b5c89b3ddc6b89f7057d` |
| Archived Mochi.exe 0.2.0 | 29,392,384 | `8651032d57c2c117dd8e3d635e3c6341665e23cca785cb551ead3b9c7a900d43` |
| Archived Mochi.exe 0.3.0 | 37,879,296 | `e37459384a055939d898672b31e79c7c36337e76d83d1dd278ecdbe013bc3f06` |
| Archived Mochi.exe 0.3.1 | 37,901,824 | `988a71e474f0d9a8d238d8961d70761f70ab70f590eae9ad9c7fd92c98350775` |
| Archived Mochi.exe 0.4.0 | 39,199,744 | `501a613bfe470c4de72b43066235bab0378c37dd83925251fa0fc42a7901bf11` |
| Archived Mochi.exe 0.5.0 | 44,548,096 | `bc17b3e4c63217bb869c8cefbf1c31fcf794d0790416b481dabdee7b0d4dc7e9` |
| Mochi.exe 0.5.1 | 44,550,144 | `783a3ec8c88b01b176827feab1c2ba74a8e0b8e1ca30b3ffcc3997a5c5b60eab` |

The [signature results](evidence/signatures.csv) also identify the local executable as unsigned. The original manifest labels Mochi proprietary. The [third-party notices](evidence/package/_up_/THIRD_PARTY_NOTICES.md) name BongoCat and WindowPet as references. Their license notices do not establish permission to redistribute Mochi.

## Installer and Windows footprint

The setup program has an x86 NSIS 3 Unicode stub with an `asInvoker` manifest. It wraps a 64-bit payload. 7-Zip tested the solid LZMA archive successfully. Its ten entries comprise six installer DLLs, a wizard bitmap, the application, the notices and an uninstaller. See the [archive listing](evidence/package-list.txt) and [installer imports](evidence/setup-imports.txt).

At byte 54,272 the NSIS header gives an uncompressed header length of 79,832 bytes. The installer has 1,891 instruction records and the unpacked uninstaller has 629. I decoded their UTF-16 string tables and matched selected operands against those records. The [string index](evidence/nsis-strings.csv) renders common NSIS variables symbolically. These are predicted effects. Conditional branches and user selections affect the actual machine.

| Operation | Recovered evidence |
|---|---|
| Installation directory | Setup record 1006 assigns string 2201, `$LOCALAPPDATA\DesktopCat`, to `$INSTDIR`. Existing install metadata and the directory picker may change it. |
| Runtime | The installer looks up the WebView2 client in EdgeUpdate registry locations. Missing-runtime strings specify a Microsoft bootstrapper at `https://go.microsoft.com/fwlink/p/?LinkId=2124703` with silent install arguments. |
| Registration | `Software\desktopcat\DesktopCat` and `Software\Microsoft\Windows\CurrentVersion\Uninstall\DesktopCat` appear with version, display icon, publisher and uninstaller values. |
| File and URL opening | Records 1137–1148 refer to `Software\Classes\.desktopcat`, `DesktopCat Character` and the `desktopcat` URL scheme. Both open handlers pass the argument to `desk_pet.exe`. |
| Shortcuts | Desktop and Start menu links use the DesktopCat name and the application identifier `com.desktopcat.desktopcat`. |
| Removal | Uninstaller strings include a delete-application-data option. Records 600–601 reference both roaming and local `com.desktopcat.desktopcat` folders. Preserve any character files and settings you want before opting into removal. |

## Native host and web application

The [PE headers](evidence/headers.txt) show an AMD64 GUI executable with six sections, entry RVA `0xA750F0`, high-entropy address randomization, dynamic base and NX compatibility. It contains a CodeView reference to `desk_pet.pdb`. The package contains no matching PDB, Rust project, frontend project or source maps. The link timestamp encodes 14 December 2026 at 22:15:10 UTC. PE timestamps alone cannot establish release provenance.

The [import listing](evidence/imports.txt) contains 392 named entries across 25 descriptors, representing 23 case-insensitive DLL names. Imported APIs describe capabilities. For example, the presence of `BitBlt` and `SendInput` alone cannot establish screen capture or synthesized input by pet logic.

I found 91 crate/version pairs in embedded source paths. Examples include Tauri 2.11.2, Wry 0.55.1, WebView2 COM 0.38.2, Tokio 1.52.3, reqwest 0.13.4, rustls 0.23.41 and zip 4.6.1. The [crate list](evidence/rust-crates.csv) is a lower bound because release builds can omit paths. Native application paths include `src\lib.rs`, `monitors.rs`, `commands\device.rs`, `commands\bubble.rs`, `commands\holiday.rs`, `pet_packages\archive.rs` and `official_cats\client.rs`.

```text
Windows input, displays, tray, file associations
                 ↕
Rust host · device listener, monitor cache, package manager, updater
                 ↕  Tauri commands and events
WebView2 · index.html · React 18.3.1
    ├─ main        Phaser 3.90.0 scene → atlas frames → transparent window
    ├─ #/settings  Mantine controls, preferences, diagnostics and catalog
    ├─ #/bubble    Short messages and actions
    └─ #/holiday   Activity overlay
```

The entrypoint at lines 110837–110868 selects the route and loads the settings provider and CSS on demand. Lines 10139–10157 wrap invoke, listen and emit. The [IPC index](evidence/ipc.csv) groups 38 command candidates and 21 named events. It separates frontend line hits from contiguous native literals. Some native comparisons are compiled as fragments. Some frontend wrappers are unused, such as the folder-import branch where the visible button calls the file picker at line 110128. An indexed name is not proof of an accessible command.

### Exact resource recovery

The web table occupies 288 bytes starting at file offset `0x1ee8f60`. Each record contains two 64-bit pointer/length pairs for a path and Brotli data. For this exact build, subtract `0x140aa3000` and add `0xaa1a00` to map a pointer in the read-only section to a file offset. All nine records decoded to a combined 23,038,935 bytes. The four script hashes matched the adjacent embedded SHA-256 strings. The same 7,419-byte Mochi manifest occurs in native data at `0x1ef42e8`.

| Recovered object | Use |
|---|---|
| [index.html](recovered/index.html) | Transparent host page with one module entry |
| [Main JavaScript](readable/assets/index-BC6UTIbd.js) | Vite bundle with React, Phaser, Zustand-style state, Tauri bindings and pet logic |
| [Autostart](readable/assets/index-BOMbZNC8.js) and [store](readable/assets/index-DMxHgxVi.js) | Lazy plugin bindings |
| [Settings module](readable/assets/index-CaOJNSwT.js) and [CSS](readable/assets/styles-D2wHtcHV.css) | Mantine components and styles |
| [Manifest](recovered/pets/cat-demo/runtime/pet.json), [frame map](recovered/pets/cat-demo/runtime/atlas.json) and [atlas](recovered/pets/cat-demo/runtime/atlas.png) | Mochi character data |

The original web bytes are under `recovered/`. Prettier 3.9.9 formatted the copies in `readable/`. Minified names remain. The 64-pixel icon was extracted from PE resource 5 separately. [assets.csv](evidence/assets.csv) contains byte offsets, sizes and hashes for the nine web files.

## How the original pet behaves

### Startup and rendering

1. The direct-download build selects the `direct` channel at lines 97440–97444. Main and settings windows hydrate preferences. The app checks the actual autostart plugin state and synchronizes the language with Rust.
2. Package selection combines installed characters with any current trial. A missing selection resolves to bundled Mochi. A reload generation counter discards stale asynchronous results and disposes of the prior Phaser game. If the manifest cannot load, the bundle has a smaller code-drawn fallback. See lines 97707–97739, 97820–97961 and 101851–101909.
3. Phaser selects its renderer automatically and creates a transparent scene at lines 101880–101890. The pet uses a 512 × 512 source frame, a foot anchor at (256, 496), a 432 × 456 hitbox at (40, 40), and visible presets of 128, 160 and 192 pixels. The corresponding original canvas sizes are 144, 176 and 208. The sprite sheet is 4608 × 7680 with a 9 × 15 grid. All 133 referenced rectangles fit, with no rotation or trimming.
4. Idle, blink and sleep poses can use a 20 fps render cap. Active gestures, typing, feeding, performance and chase lift that cap. Hiding the pet suspends the game loop. Animation playback itself uses the manifest's per-state frame rates. See lines 99329–99350, 99853–99891 and 99989–100008.

The [animation inventory](evidence/animations.csv) shows each frame count, fps, loop setting, priority, hold and nominal duration. The scene also applies minimum reaction times and a separate automatic behavior table. For instance, the manifest gives `idle_look` a 20-second cooldown while the automatic chooser uses 16 seconds.

### Motion and gestures

| Mechanism | Recovered behavior | Main bundle lines |
|---|---|---|
| Standard and lively | Automatic behavior after 10 or 4 seconds. Sleep after 120 or 600 seconds of inactivity. Walk weight 14 or 48. These are relative weights. | 98933–99001, 100407–100481 |
| Movement | Walk at 56 logical px/s for 6 seconds. Crawl at 18 px/s for at least 5 seconds. Facing changes by horizontal flip. At a walking boundary there is an 18% chance of a 1.6-second climb. | 99002–99009, 99393–99412, 101542–101633 |
| Click-through | The scene maps pointer position to the current frame. Outside zones, alpha at or below 24 is treated as transparent. Native cursor passthrough is toggled separately. | 101163–101177, 101683 |
| Taps and holds | The drag threshold is 8 pixels, head hold 300 ms and double-tap interval 280 ms. Head, body, both flanks, legs and tail have separate responses. Repeated tail interactions have a 10-second cooldown. | 99013–99066, 101211–101276, 101362–101373, 101426–101474 |
| Drop and feeding | Release plays fall → land, with a 50% jump chance. Feeding plays eat → happy and has a 15-second cooldown. | 101374–101405, 101479–101516 |
| Pointer chase | Target coordinates are clamped to the monitor. Running uses 230 logical px/s, pouncing 360. A pounce starts inside 210 px with a 2.6-second cooldown. At 42 px the cat can swat twice and it resumes pursuit at 64 px. | 99098–99154, 101006–101116 |
| Performance | A 22-step default routine is available from the menu. Tapping head, body, legs and tail in order also triggers it, with at most three seconds between entries. | 99351–99385, 101211–101214, 101288–101356 |
| Companion timer | Focus presets are 15, 25 and 50 minutes. A break lasts 5 minutes. Optional water and stretch prompts alternate at 45, 60 or 90 minutes. Focus limits idle actions to a quieter set. | 96479–96622, 97212–97436, 98974–98989 |

### Input and privacy

The [hook routines](evidence/hooks.asm) call the same import thunk at `0x140A74E7A`. The arguments at `0x14089ECA8` and `0x14089ECEA` are 13 and 14 with zero thread IDs. These correspond to low-level keyboard and mouse hooks according to [Microsoft’s SetWindowsHookExA reference](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexa).

In the [device handler](evidence/device-handler.asm), the press branch increments a counter at `0x1400E9ED8`. A comparison with the internal key variant selects a three- or six-byte value. The two string addresses at `0x1400E9F1A` and `0x1400E9F21` resolve to `Escape` and `Key` at raw offsets `0x1ef31dc` and `0x1ef31e2`. The handler references `device-changed` for main and settings. The separate release branch increments a counter and jumps to cleanup.

The interface starts listening at line 100064, tracks mouse coordinates and button names, and recognizes Escape for the holiday overlay. The ordinary keyboard case starts typing and resets inactivity. Repeated input extends a 700 ms timeout. Visible settings poll diagnostic counters every second, including event type and last error. See lines 100149–100269 and 110186–110195, 110288–110329. The clipboard write at line 110372 copies a fixed support contact.

The [publisher’s privacy statement](https://desktopcat.com/privacy) describes local input handling and no usage telemetry. The inspected event path supports that account. No packet trace, memory dump, filesystem trace or independent review of every native dependency was performed. The findings cannot rule out all other handling of input.

## Settings, packages and network

### Local state

The direct build uses the Tauri store with autosave for `settings.json`. Browser fallback uses the key `deskpet-settings` in local storage. The typical Windows base is `%APPDATA%\com.desktopcat.desktopcat`, inferred from the application identifier, scopes, installer data and [Tauri path documentation](https://v2.tauri.app/reference/javascript/api/namespacepath/#appdatadir). Actual installed paths were not inspected.

Settings include size, autostart, selected character, onboarding, language, activity per pet, guide completion, trial history, custom names, focus duration, wellness interval and saved position. Defaults are medium, Mochi, system language, autostart off, 25-minute focus and wellness off. Autostart can be changed through the plugin. The host references the Windows Run and StartupApproved registry locations. See lines 97452–97619 and raw offset `0x1f7c4fe`.

Native strings also name `official-unlock.json`, `official-cat-downloads`, `pet-package-staging`, `pet-package-backups` and `.desktopcat-install.json`. Treat saved unlock data as private. Asset scopes include `$APPDATA/pets/**` and `$APPDATA/trial/pets/**`. Those scopes and names establish expected locations and roles, not the existence of files on this computer.

### Character import

A file-open event or URL is queued for the settings window. The frontend drains pending requests and distinguishes an unlock link from a package path. It handles overwrite confirmation, selects a successfully imported character and broadcasts a package change. See lines 96142–96153 and 109321–109398.

The [native reader](evidence/package-reader.asm) expects a flat ZIP with exactly three regular files. Its diagnostics cover duplicate entries, names outside the allowlist, nested or unsafe paths, encryption, invalid UTF-8, multi-volume archives and ZIP64. I found checks on the declared and extracted sizes. The [size dispatch](evidence/package-limits.asm) and [manifest reader](evidence/manifest-reader.asm) provide the following bounds.

| Item | Bound | Native address |
|---|---:|---|
| Archive | 100 MiB | `0x1402954CF` |
| Entry count | Exactly 3 | `0x1402959FB`, `0x140295B32` |
| pet.json | 1 MiB | `0x1402953A1` |
| atlas.json | 10 MiB | `0x1402953E7` |
| atlas.png | 190 MiB | `0x1402953C1` |
| Combined decompressed size | 200 MiB | `0x140295F43`, `0x140295FD9` |
| Image dimensions | 8192 per side and 67,108,864 pixels | `0x14031E914`–`0x14031E93A` |

Additional strings and branches cover schema version, reserved ID, idle animation, frame references and bounds, preset keys, anchors, interaction zones, animation limits and performances. The staging, backup, promotion and restore diagnostics suggest recovery from interrupted installs. I did not test rejection cases or simulate an interrupted update.

### External contacts

| Trigger | Destination or data | Evidence |
|---|---|---|
| App launch and manual update | `https://releases.desktopcat.com/releases/latest.json?platform={{target}}-{{arch}}`. Expected substitution is `windows-x86_64`. Version and platform user-agent strings are present. | Raw offsets `0x1f1c230`, `0xaa6121`, bundle 97677–97705 and 101697–101735 |
| Official catalog becomes visible | `https://desktopcat.com/cats/{id}/showcase.webp` | 96154–96156, 109400–109406 and 109499–109513 |
| Official character request | `https://desktopcat.com` and the path prefix `/api/app/official-cats/`. Ticket data includes URL and SHA-256. The final file host is supplied at runtime. | Raw offsets `0x1ef4280`, `0x1f118da`, `0x1f11970` and nearby download errors |
| Checkout, recovery and support | Vendor checkout with character and return-path parameters, account recovery, localized support and contact pages, and an external X profile | 96157–96163 and 110181–110185 |
| WebView2 missing | Microsoft bootstrapper | [Installer strings](evidence/nsis-strings.csv), index 2453 |

The automatic checker starts after 5 seconds and wakes hourly. A successful check suppresses further checks for 24 hours in that running instance. Failed checks can retry on the next tick. The timer state is held in memory, so a fresh launch can check again. An available version prompts the user, and the settings action invokes download and install at lines 110352–110369 and 110646. A Minisign public key appears next to the endpoint. [Tauri's updater documentation](https://v2.tauri.app/plugin/updater/) describes the separate update signature mechanism. No update signature was tested.

The client lists six additional characters. The [publisher’s catalog](https://desktopcat.com/cats) describes five-minute daily trials. The UI records the date after a successful trial start, prioritizes the active trial package and checks expiry every five seconds. Upon expiry it ends the trial and resolves the saved selection. The host contains signature and claim validation errors for unlock links and size, hash and expected-ID checks for downloads. No paid content, authorization tokens or downloaded characters were obtained.

## Reconstruction and verification

Version 0.5.1 of the Rust reconstruction includes a [pet selector](README.md) that stays open through repeated choices, five cats, five dogs and species-specific actions. The [new artwork](pets/PROMPTS.md) includes nine pet sheets, three sheets with 56 additional poses and one sheet with food and toys. Fetch, laser chase, automatic jumps and the seven playable chase targets are additions to the local project. The original DesktopCat installer is unchanged.

In the supplied recording of version 0.4.0, Maple moved backward during the descent and returned to the takeoff spot. The original jump calculation applied the same arc to both axes. Version 0.5.0 advances the pet's horizontal position separately, limits travel at the screen edge and uses the arc only for height. The pet keeps watching after landing and can turn toward a moving pointer. [Rendered replay](evidence/maple-replay.png) shows two jumps with simulated pointer positions.

In the recording of 0.5.0, Maple offered a paw short of the pointer at 6.3 seconds and jumped past the pointer at 12 seconds. Version 0.5.1 uses each pet's visible forepaw position to choose a close touch, a low pounce or a high leap. The pet adjusts its position before takeoff and follows small pointer movements during ascent. Food and toys track the cursor tip within the display margins. [Contact preview](evidence/cursor-contact.png) shows the rendered poses with simulated pointers.

[The new Rust application](src/main.rs) uses a Win32 layered, non-activating, topmost window with a tray menu. [Its scene](src/pet.rs) plays the recovered frames, premultiplies the alpha for Windows, implements weighted idle choices and uses elapsed time for playback. It loads no web bundle and has no updater, purchasing, external pack installation or original program dependency.

The new program uses notification-only keyboard activity, a timer and cursor position. It registers only the keyboard for raw input and dispatches the event without retrieving its payload. This includes releases and may extend the animation slightly. It checks only the left mouse button during a pending gesture. The original and [new imports](evidence/rust-imports.txt) differ accordingly. The local build uses its own settings directory, native menus and tray notifications. It approximates the original hit handling and movement at work-area boundaries, and omits the original settings screens, tutorial, content store and seasonal overlay.

**Checks completed.** The archive test passed. The nine resource hashes, four embedded script hashes, all referenced frame names and rectangle bounds passed. All seven Rust release tests passed, including simulated catches with all 70 pet and item combinations, overhead treats, misses, two successive jumps in opposite directions, right-edge landings, sprite rendering, fetch, saved preferences and hidden Windows layered-window drawing. A contact test verified that the cursor tip touched a visible paw across eight scenarios for each of the ten pets. Clippy passed with warnings treated as errors. An isolated Windows test sent menu messages to a separate copy of 0.5.1 and checked repeated pet selections, the seven chase choices, stopping, species-specific actions, dismissal, laser visibility and jumps. The desktop copy started with Maple visible. Physical mouse and keyboard input, monitor changes and long-running notifications remain unverified.

### Reproduce the checks

Run from this folder in PowerShell. The first command uses the supplied file only for SHA-256 comparison. The verifier reads the extracted PE as data and will refuse a different build. It recreates missing web files without replacing edited files.

```powershell
node .\verify.cjs "$HOME\Downloads\DesktopCat_0.5.0_x64-setup.exe"
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
Get-FileHash .\Mochi.exe -Algorithm SHA256
```

The workspace includes [original file hashes](evidence/files.csv) and [local build hashes](evidence/rust-sha256.txt). The source-only archive omits the original program, installer DLLs, web bundles and inspection evidence. The [user guide](README.md) describes how to build and control the pet.
