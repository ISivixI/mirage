# Mirage

Mirage is a macOS-style desktop for Windows 11, written in Rust. It hides the Windows taskbar and adds:

- **A dock** that magnifies icons under the pointer. It shows running apps, can auto-hide, and you can drag icons to rearrange them.
- **Control Center**, opened from a button in the dock: Wi-Fi, Bluetooth, volume, brightness, network and power.
- **Modern Clock**, a big weekday/date/time clock on your wallpaper.
- **Launchpad**, a grid of every installed app (both desktop and Microsoft Store apps). It opens as a frosted layer over your desktop, with search, pages and folders, and you can arrange the icons yourself.
- **A Settings window** where you can change nearly everything. Changes apply immediately.

## Download

Get `mirage.exe` from the [**Releases**](../../releases/latest) page and double-click it. You don't need to install anything. Windows SmartScreen may warn you because the file isn't signed. If it does, click **More info → Run anyway**.

## Build it yourself

You need Rust installed from https://rustup.rs.

**On Windows**, use the default MSVC toolchain. The installer offers to add the Visual Studio C++ Build Tools that it needs.

```powershell
git clone <this repository>
cd mirage
cargo build --release
.\target\release\mirage.exe
```

**From Linux**, you can cross-compile instead:

```bash
rustup target add x86_64-pc-windows-gnu
sudo apt install mingw-w64          # or your distro's mingw-w64 package
cargo build --release --target x86_64-pc-windows-gnu
# -> target/x86_64-pc-windows-gnu/release/mirage.exe
```

The build produces a single `mirage.exe`. You can copy it anywhere. Settings are saved in `%APPDATA%\Mirage\config.json`.

## Using it

### First-run setup
The first time Mirage opens (and the first time each new feature version runs), a short setup walks you through seven steps: welcome, look (light/dark/auto, accent colour, glass style), dock (position, size, magnification, auto-hide), icon style, desktop clock, **start with Windows?**, and done. Every choice applies live, so you can watch the dock change behind it. **Skip setup** is in the top-right corner. To run it again, use **Run setup again** in Settings.

### Dock
| Do this | What happens |
|---|---|
| Click an icon | Opens the app. If it's already open, switches to it. If it's already in front, minimizes it. |
| Middle-click | Opens a new window. |
| Right-click an icon | Shows the app's open windows, plus New Window, Keep in Dock / Remove from Dock, Change Icon, Show in File Explorer and Quit. |
| Right-click the dock background | Magnification, auto-hide, position (left, bottom or right), Launchpad, Settings. |
| Drag an icon sideways | Moves it to a new spot. |
| Drag an icon up and away | Removes it from the dock. |
| Drop a file, shortcut or `.exe` onto the dock | Keeps it in the dock. |

### Launchpad
- To open it, click the Launchpad icon in the dock or press **Ctrl + Alt + Space**. You can change the shortcut, or set a hot corner, in Settings.
- Start typing to search. **Enter** opens the first result.
- To change pages, scroll, swipe, use the ← → keys or click the dots.
- Drag an app onto another app's position to move it. Drop an app onto the *middle* of another app to make a folder. Drop an app onto a folder to put it inside.
- Right-click an app to keep it in the dock, rename it, change its icon, move it to a folder, hide it, or show it in File Explorer.
- Apps sit on translucent cards. To show plain icons instead, turn off "Show each app on a card" in Settings → Launchpad.
- **Esc** or clicking empty space closes Launchpad.

### Adding apps to Launchpad
Click the **+** next to Launchpad's search box. Mirage lists what it finds on your PC:
- Steam games (with their artwork)
- Epic games
- shortcuts on your desktop
- installed programs
- any Start-menu apps that are hidden

Click **Add**, and you're done. You can also drag any `.exe`, shortcut or game straight onto Launchpad, or use **Browse**. By default Launchpad shows **Essentials only**: everyday apps like Steam, Discord, Modrinth, Claude, ChatGPT, Spotify, browsers and game launchers, plus anything you add with +. Microsoft 365 apps, file managers, games, coding tools and system utilities are hidden. Turn Essentials off in Settings → Launchpad to see more.

### Icons
Settings → **Icons** gives every app a matching look using real icons from popular open-source icon themes. Pick a style:

| Style | Source |
|---|---|
| macOS Big Sur | WhiteSur icon theme (vinceliuice) |
| macOS Tahoe | MacTahoe icon theme (vinceliuice) |
| Windows 11 Fluent | Fluent icon theme (vinceliuice) |
| Papirus | Papirus icon theme |
| Colloid | Colloid icon theme (vinceliuice) |
| Tela Circle | Tela Circle icon theme (vinceliuice) |
| Brand logos | official full-color logos via [Iconify](https://iconify.design) |

Mirage matches each of your apps to the theme and downloads just those icons from GitHub the first time (you need internet). If a theme doesn't have an app, Mirage uses that app's brand logo instead. To turn that off, uncheck "When a style has no icon for an app…".

- **Import an icon pack:** downloaded a pack from IconScout, gnome-look.org or anywhere else? Choose **Import a .zip…** or **Import a folder…** and Mirage matches the files to your apps by name.
- **One app:** click **Change** next to any app. You can choose that app's icon from every style at once, search for icons, keep its own icon, or use an image file. Right-click → Change Icon… in the dock or Launchpad jumps straight there.

Downloaded icons are saved in `%LOCALAPPDATA%\Mirage`, so they keep working offline. The icon themes are GPL-3.0; app logos belong to their owners.

### Control Center
The switches icon at the right end of the dock opens **Control Center** right above it. It has:
- Wi-Fi and Bluetooth toggles, plus network and sound shortcuts
- a volume slider (click the speaker to mute)
- a brightness slider, on monitors that support it
- Windows Settings and Mirage Settings
- Notifications, and **Show Windows taskbar** for tray icons when the taskbar is hidden
- Lock, and **Power** (Sleep, Restart, Shut Down, Sign Out; the last three ask first)

Click anywhere else to close it. You can hide the button in Settings → Dock.

### Modern Clock
A big clock on your wallpaper, under every window: the weekday in wide letters, with the date and time beneath. It's a port of [Modern Clock for GNOME](https://extensions.gnome.org/extension/9882/modern-clock/) (itself based on Modern Clock for KDE). It uses the same fonts, sizes and default look, and scales with your screen. In Settings → **Clock** you can:
- place it anywhere (or pick a preset spot)
- show or hide the weekday, date and time
- choose a full or short weekday, four date styles, and 12- or 24-hour time
- change each line's font, size, letter spacing, colour, and text before or after it. The fonts are Anurati, Poppins, Orbitron, Michroma, Audiowide, Bebas Neue, Righteous, Quicksand, Space Mono, Major Mono Display, Monoton, Segoe UI, Segoe UI Light, Bahnschrift and Consolas. Fonts that don't come with Windows download once, the first time Mirage runs.
- use your accent colour, or add a soft shadow for light wallpapers

The clock window only redraws once a minute.

### Settings
Settings opens on one simple page with just the essentials: theme and accent colour, dock position, size, magnification and auto-hide, icon style, the desktop clock, Launchpad essentials, and start with Windows. For everything else, click **Advanced settings** at the bottom of the page.

**Uninstall Mirage…** is at the bottom too, and in Advanced settings → About. After you confirm, it:
- puts the Windows taskbar back
- stops Mirage starting with Windows
- deletes its settings (`%APPDATA%\Mirage`) and its downloaded icons and fonts (`%LOCALAPPDATA%\Mirage`)
- deletes `mirage.exe` itself That opens the full tabbed settings, and the ← button at the bottom of its sidebar brings you back.

### Things you can customize (Advanced settings)
Dock: position, icon size, spacing, padding, distance from the screen edge, magnification on/off, magnification size and width, auto-hide and its delay, running-app indicator (dot, bar or none), labels, bounce on launch, icon shadows, full-width mode, and which extras appear (Launchpad, Recycle Bin, running apps).

Launchpad: cards on/off, columns, rows, icon and label size, sort order (A–Z, most used, or your own), background (frosted desktop, tinted desktop or blurred wallpaper), how much the background is dimmed, hiding uninstallers, and the opening animation.

Clock: on/off, position, formats, and per-line font, size, spacing, colour and decorations, with a live preview.

Appearance: presets (Glass, Frosted light, Midnight, Solid graphite, Rose, Ocean), light/dark/auto, accent colour, glass tint, dock and menu-bar opacity, corner roundness, border, and interface scale.

Apps: rename apps, set a custom icon for any app (PNG, ICO, JPG, BMP or WebP), hide apps, manage folders, and reorder the dock.

General: what happens to the Windows taskbar (hide, auto-hide or leave alone), start at sign-in, keeping maximized windows clear of the dock, and hiding Mirage while a fullscreen game or video is in front.

**Maximized and fullscreen apps get the whole screen.** When the window you're using is maximized (the ☐ button), the dock slides away and the app fills the screen. Push the pointer to the screen edge to bring the dock back, like on a Mac. Fullscreen games, videos and F11 hide the dock completely. Both only apply to the dock's own screen. To turn this off, use "Hide for maximized apps" in Settings. Only real app windows count as fullscreen, so invisible overlays (from Claude, NVIDIA, Discord or Game Bar) can't hide the dock.

If you open `mirage.exe` while Mirage is already running (say, an older version that started when you signed in), the copy you just opened takes over.

Mirage keeps a small log at `%LOCALAPPDATA%\Mirage\mirage.log` with the version it started as, any crash, and which window made the dock hide.

## Icon

The app icon (a sunset with its mirage reflected on the horizon) lives in `assets/`. `assets/themes/` holds each icon theme's list of icon names, used to match apps without asking GitHub. `assets/make_icon.py` redraws it; `build.rs` embeds `assets/mirage.ico` into the exe.

App icons Mirage pulls from Windows are cached in `%LOCALAPPDATA%\Mirage\icon-cache`, so Launchpad is instant after the first run. Settings → About → **Clear icon cache** refreshes them.

## If something goes wrong

Mirage restores the Windows taskbar when it quits normally. It also does this after a crash, and the next time it starts after being force-killed. If the taskbar is ever stuck hidden, run:

```
mirage.exe --restore-taskbar
```

You can also restart Explorer: open Task Manager, select "Windows Explorer" and choose Restart. The Settings window has a Restart Explorer button too.

## Known limitations

- **Tray icons** (Discord, Steam, OneDrive…) only exist inside the Windows taskbar. Use **Show Windows taskbar** in Control Center to reach them, or pick "Auto-hide it" in Settings → General.
- Mirage only uses the **primary monitor**.
- The dock is translucent, but it doesn't blur the windows behind it. Launchpad does use a blurred copy of your wallpaper.
- Running apps are matched to dock icons by executable path and AppUserModelID. Apps that launch through a helper process can sometimes show up as a separate icon. If that happens, right-click the extra icon and choose Keep in Dock.

## Project layout

```
src/
  main.rs          start-up, single instance, taskbar safety net
  app.rs           app state, window placement, menus, actions
  dock.rs          the dock (layout, magnification, auto-hide, drag & drop)
  launchpad.rs     Launchpad (grid, search, paging, folders, prompts)
  clock.rs         Modern Clock desktop widget
  control.rs       Control Center (Wi-Fi, Bluetooth, volume, brightness, power)
  setup.rs         first-run setup
  settings.rs      the Settings window
  design.rs        the app's visual style (navy surfaces, cards, hero band, pill controls)
  theme.rs         colours, fonts, presets
  config.rs        settings model (serde → JSON)
  services.rs      background threads: window watcher, icons, app list, wallpaper, hotkey
  platform/sys.rs  Win32: taskbar, work area, windows, activation, menus, power, registry
  platform/shell.rs Shell/COM: All-apps list, icon extraction, AUMIDs, file picker
  platform/system.rs volume, brightness, Wi-Fi/Bluetooth radios, network status
```

Built with [egui/eframe](https://github.com/emilk/egui) for drawing and [windows-rs](https://github.com/microsoft/windows-rs) for the Win32 and Shell APIs.

## Credits

- Modern Clock design: [Modern Clock for GNOME](https://github.com/Tony-Rain/modern-clock-gnome) by Tony-Rain, based on Modern Clock for KDE by Prayag2.
- Fonts: **Poppins** (SIL Open Font License 1.1) is in `assets/fonts/`. **Anurati** is free for personal use only, so it isn't included here: Mirage downloads it the first time it runs, from the Modern Clock for GNOME repository (saved in `%LOCALAPPDATA%\Mirage\fonts`). Until then, the weekday is shown in Poppins. The other downloadable clock fonts (Orbitron, Michroma, Audiowide, Bebas Neue, Righteous, Quicksand, Space Mono, Major Mono Display, Monoton) come from the [Google Fonts](https://github.com/google/fonts) repository, under the SIL Open Font License.
- Icon themes: WhiteSur, MacTahoe, Fluent, Colloid and Tela Circle by vinceliuice, and Papirus (all GPL-3.0). Brand logos come via Iconify.

## License

Mirage's code is released under the [MIT License](LICENSE). The bundled Poppins font is under the SIL Open Font License 1.1. Icons that Mirage downloads at runtime keep their own licenses (the icon themes are GPL-3.0, and app logos belong to their owners).
