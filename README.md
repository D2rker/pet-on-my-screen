# Mochi Desktop Pets

**Windows 10 and 11, x64** · **Rust** · **v0.5.1**

Mochi is a native Windows app written in Rust that puts an animated cat or dog on your desktop. Choose from ten pets, drag yours to a favorite spot, and hover nearby. A cat might swat at the pointer. A dog might offer a paw. Both can leap for treats while you keep control of the mouse.

<p align="center">
  <img src="evidence/cursor-contact.png" width="620" alt="Maple and other pets reaching the pointer tip with a raised paw, a low pounce, or a high jump">
</p>

## Quick start

1. Double-click `Mochi.exe` to run the packaged app without an installer. Working from a Git checkout? [Build from source](#build-from-source) first.
2. Look near the lower-right corner of your primary display for Mochi, the Ragdoll cat.
3. Right-click the pet or its system tray icon and select **Choose pet**. The picker stays open so you can try several pets. Press **Esc** or click outside to finish.
4. Try **Chase cursor → Fish**. Move the mouse to lead your pet, then pause so it can leap, catch the fish, and eat it.

**Lost your pet?** Right-click the tray icon and select **Bring here**. Only one pet runs at a time. Launching the app again shows a hidden pet or opens its menu.

## Meet the pets

| Cats | Dogs |
| --- | --- |
| **Mochi** · Ragdoll | **Biscuit** · Welsh corgi |
| **Ginger** · Orange tabby | **Maple** · Golden retriever |
| **Luna** · British Shorthair | **Koda** · Siberian husky |
| **Pip** · Tuxedo | **Dot** · Dalmatian |
| **Peaches** · Calico | **Toffee** · Dachshund |

**Cats** groom, knead, stalk, stretch, and pounce. Try **More actions → Laser chase** to guide a darting red light with your mouse.

**Dogs** bow, sniff, wag their tails, and roll over for belly rubs. Choose **Play fetch** to throw a tennis ball and watch your dog bring it back.

## Play with the pointer

Hover near an idle pet for a quarter of a second. Keep the pointer low for a pounce or raise it for a jump. After landing, the pet keeps watching. Move the pointer to the opposite side to prompt [another jump](evidence/maple-replay.png).

For a longer game, right-click and open **Chase cursor**.

| Choose | What happens |
| --- | --- |
| Fish, Chicken drumstick, or Bone biscuit | The pet catches the snack and eats it in bites. |
| Ball of yarn, Tennis ball, or Rubber duck | Cats bat the toy away. Dogs catch it in their mouths. |
| Butterfly | The butterfly flutters free after a catch. |
| Pointer only | The pet follows the pointer along its current ground line and jumps to reach it. |

Items follow the pointer tip and shift inward at screen edges to stay visible. Pull the item away during a leap and your pet can miss. After a catch, move about half a pet width to start the next round. Click the pet or select **Chase cursor → Stop chasing** to finish.

## Controls

| Gesture or menu item | Result |
| --- | --- |
| Hold the head for 300 ms, then release | Pet your companion. |
| Double-click the head | Cats jump. Dogs bow. |
| Double-click the body | Roll over. |
| Tap the front paws | Dogs offer a paw. Cats groom on a single tap and swat on a double tap. |
| Drag and release | Move the pet, including to another monitor. |
| **Feed**, **Walk**, **Jump**, or **Nap** | Start the selected action. Feeding has a 15-second cooldown. |
| **Perform** | Watch a 22-step cat routine or a 10-step dog routine. |
| **Size** and **Lively activity** | Choose 128, 160, or 192 logical pixels and adjust how often the pet acts on its own. |
| Click the tray icon | Hide or show the pet. |
| **Quit** | Save preferences and exit. |

To trigger **Perform** without the menu, tap the head, body, paws, and tail in order with less than three seconds between taps.

## While you work

- **Catch nearby cursor** enables automatic reaches and jumps. You can still start a chase manually with this setting off.
- **React to typing** lets the pet respond to keyboard activity while visible. The app uses Windows input notifications without reading key values or recording typed text.
- **Focus timer** quiets the pet for 15, 25, or 50 minutes. You can also start a five-minute break. Reopen the menu to check the time left or stop the timer.
- **Water and stretch reminders** alternate every 45, 60, or 90 minutes. They’re off by default and pause during a timer.

Mochi runs locally. It saves your pet, position, and preferences in `%LOCALAPPDATA%\MochiRust\settings.json`. To reset them, quit Mochi, rename that file, and reopen the app.

## Build from source

Use stable Rust with the `x86_64-pc-windows-msvc` toolchain, the MSVC C++ build tools, and the Windows SDK. From the folder containing [Cargo.toml](Cargo.toml), run these commands in PowerShell.

```powershell
cargo build --locked --release
cargo test --locked --release
.\target\release\mochi.exe
```

Cargo embeds the images and animation data at build time. Keep [pets/](pets/), [recovered/icon.png](recovered/icon.png), and the [Mochi animation files](recovered/pets/cat-demo/runtime/) in their original locations. You can build without installing DesktopCat. Add `--offline` to both Cargo commands if the dependencies are cached.

The local `Mochi.exe` is unsigned and includes an icon, version information, and a statically linked C runtime. The commands above use Cargo’s default packaging.

## How it works

[**src/main.rs**](src/main.rs) creates a transparent, always-on-top Win32 window and handles the tray icon, menus, input, display scaling, timers, and settings.

[**src/pet.rs**](src/pet.rs) loads the sprite sheets and controls each pet’s actions. It measures distances in pet widths so the same chase works at different sizes. During a leap, horizontal movement determines where the pet lands. A separate arc sets its height, using the front paw of the current pose to aim at the target.

Tests cover sprite rendering, settings, menus, landing positions, and all 70 pet and item combinations. They also check that the pointer tip lands on visible paw pixels in eight simulated scenarios per pet.

## Project background

Mochi began as a Rust reconstruction of the local desktop pet in DesktopCat 0.5.0. It adds nine companions, species-specific actions, and cursor games. The project leaves out the vendor’s account services, catalog, web settings, autostart, and updater.

- [Reverse-engineering report](ANALYSIS.md) documents the original installer and the reconstruction.
- [Artwork prompts](pets/PROMPTS.md) describe the additional pets, poses, food, and toys.
- [Recovery check](verify.cjs) verifies the original embedded resources. It requires the extracted `evidence/package/desk_pet.exe`, which is excluded from Git. This check is separate from the Rust build and tests.

The [original Mochi manifest](recovered/pets/cat-demo/runtime/pet.json) marks the artwork as proprietary. Use and distribute that artwork and builds containing it only with permission.
