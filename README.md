# Mochi Desktop Pets

**Windows 10 and 11, x64** · **Rust** · **v0.7.1**

Mochi is a native Windows app written in Rust. Choose from [six cats and five dogs](#meet-the-pets), drag your companion to a favorite spot, and hover nearby to play. Guide your pet with the pointer or [start a mouse chase](#chase-mouse) on its own.

![Ginger crouches, leaps to catch a fish, then eats it from a bowl.](docs/fish-chase.png)

*Ginger, the orange tabby, playing Chase cursor with a fish.*

## Quick start

1. Double-click `Mochi.exe` to run the packaged app without an installer. If you have a Git checkout, [build from source](#build-from-source) first.
2. On first launch, look near the lower-right corner of your primary display for Mochi, the Ragdoll cat.
3. Right-click the pet or its tray icon to open the menu. Try the two options below. Click either screenshot to enlarge it.

| Choose pet | Chase cursor → Fish |
| :---: | :---: |
| [![Windows pet picker with eleven portraits and a checkmark beside Tom](docs/choose-pet.png)](docs/choose-pet.png) | [![Mochi beside the Chase cursor menu showing food, toys, and pointer controls](docs/chase-cursor.png)](docs/chase-cursor.png) |
| Click a portrait or name to switch pets. The checkmark moves and the picker stays open. Press **Esc** or click outside to finish. | Move the fish with your mouse, then pause to let your pet jump and catch it. Click the pet to stop playing. |

**Lost your pet?** Right-click the tray icon and select **Bring here**. Only one pet runs at a time. Launching the app again shows a hidden pet or opens its menu.

## Meet the pets

Switching pets keeps the same position, size, and focus timer. The app remembers your last choice when you reopen it.

### Cats

| Mochi | Ginger | Luna | Pip | Peaches | Tom |
| :---: | :---: | :---: | :---: | :---: | :---: |
| <img src="docs/pets/mochi.png" width="144" alt="Blue-eyed white cat with gray ears and tail"> | <img src="docs/pets/ginger.png" width="144" alt="Orange striped cat with green eyes"> | <img src="docs/pets/luna.png" width="144" alt="Plush gray cat with amber eyes"> | <img src="docs/pets/pip.png" width="144" alt="Black cat with a white bib and socks"> | <img src="docs/pets/peaches.png" width="144" alt="White cat with orange and black patches"> | <img src="docs/pets/tom.png" width="144" alt="Tom, a blue-gray cartoon cat with white paws and green eyes"> |
| Ragdoll | Orange tabby | British Shorthair | Tuxedo | Calico | Cartoon cat |

Cats groom, knead, stalk, stretch, and pounce. Choose **More actions → Laser chase** and guide the red dot with your mouse. Bring it close to watch your cat swat at it.

### Dogs

| Biscuit | Maple | Koda | Dot | Toffee |
| :---: | :---: | :---: | :---: | :---: |
| <img src="docs/pets/biscuit.png" width="144" alt="Short-legged tan and white corgi with tall ears"> | <img src="docs/pets/maple.png" width="144" alt="Golden puppy with floppy ears and a red collar"> | <img src="docs/pets/koda.png" width="144" alt="Gray and white husky with blue eyes"> | <img src="docs/pets/dot.png" width="144" alt="White dog with black spots and a blue collar"> | <img src="docs/pets/toffee.png" width="144" alt="Chocolate and tan dachshund with long ears"> |
| Welsh corgi | Golden retriever | Siberian husky | Dalmatian | Dachshund |

Dogs bow, sniff, wag their tails, and roll over for belly rubs. Choose **Play fetch** to throw a tennis ball and watch your dog bring it back. Tap a front paw or choose **Give paw** for a handshake.

## Chase mouse

Right-click your pet or its tray icon, choose **Choose pet → Tom**, then press **Esc** to close the picker. Right-click again and choose **Chase mouse**. Tom chases Jerry left and right just above the taskbar. Jerry pauses, dodges, and escapes after a catch. Tom can jump for a pounce while Jerry stays along the bottom.

![Tom chases Jerry along the bottom of the desktop and catches him before he runs off again.](docs/mouse-chase.png)

The other ten pets chase Poppy, a field mouse with a turquoise scarf, along the same route. The mice move independently of your pointer and let clicks pass through. Click your pet or choose **Stop mouse chase** to finish.

## Play with the pointer

Hover near an idle pet for a quarter of a second. Keep the pointer low for a pounce or raise it for a jump. Your pet [aims its front paws at the pointer tip](evidence/cursor-contact.png). After landing, the pet keeps watching. Move the pointer to the opposite side to prompt [another jump](evidence/maple-replay.png).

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

Cargo embeds the images and animation data at build time. Keep [pets/](pets/), the [menu portraits](docs/pets/), [recovered/icon.png](recovered/icon.png), and the [Mochi animation files](recovered/pets/cat-demo/runtime/) in their original locations. You can build without installing DesktopCat. Add `--offline` to both Cargo commands if the dependencies are cached.

The local `Mochi.exe` is unsigned and includes an icon, version information, and a statically linked C runtime. The commands above use Cargo’s default packaging.

## How it works

[**src/main.rs**](src/main.rs) creates a transparent, always-on-top Win32 window and handles the tray icon, menus, input, display scaling, timers, and settings.

[**src/pet.rs**](src/pet.rs) loads the sprite sheets and controls each pet’s actions. It measures distances in pet widths so the same chase works at different sizes. During a leap, horizontal movement determines where the pet lands. A separate arc sets its height, using the front paw of the current pose to aim at the target.

Tests check the portraits and selection marks, simulate repeated catches across three display sizes, and cover sprite rendering, settings, landing positions, and all 77 pet and item combinations. They also check that the pointer tip lands on visible paw pixels in eight simulated scenarios per pet.

## Project background

Mochi began as a Rust reconstruction of the local desktop pet in DesktopCat 0.5.0. It adds ten companions, species-specific actions, cursor games, and a mouse chase. The project leaves out the vendor’s account services, catalog, web settings, autostart, and updater.

- [Reverse-engineering report](ANALYSIS.md) documents the original installer and the reconstruction.
- [Artwork prompts](pets/PROMPTS.md) describe the additional pets, poses, food, and toys.
- [Recovery check](verify.cjs) verifies the original embedded resources. It requires the extracted `evidence/package/desk_pet.exe`, which is excluded from Git. This check is separate from the Rust build and tests.

The Tom and Jerry sprites are adaptations of a supplied character reference. Check that you have permission to redistribute the artwork before publishing a build.

The [original Mochi manifest](recovered/pets/cat-demo/runtime/pet.json) marks the artwork as proprietary. Use and distribute that artwork and builds containing it only with permission.
