#![windows_subsystem = "windows"]

mod pet;
use pet::{Companion, Lure, Mouse, Scene, Sheet};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    mem::size_of,
    path::PathBuf,
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::*,
            Input::{KeyboardAndMouse::*, *},
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
    core::w,
};

const TRAY: u32 = WM_APP + 1;
const MENU: u32 = WM_APP + 2;
const TOGGLE: u32 = WM_APP + 3;
const RESET_TRAY: u32 = WM_APP + 4;
const MENU_CLOSED: u32 = WM_APP + 5;
const FIRST_PET: i32 = 100;
const LAST_PET: i32 = FIRST_PET + Companion::ALL.len() as i32 - 1;
const FIRST_LURE: i32 = 400;
const LAST_LURE: i32 = FIRST_LURE + Lure::ALL.len() as i32 - 1;
const ICON: &[u8] = include_bytes!("../recovered/icon.png");
const CLASS: *const u16 = w!("MochiRust.NativePet");
static TASKBAR: std::sync::OnceLock<u32> = std::sync::OnceLock::new();

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    pet: Companion,
    size: i32,
    lively: bool,
    typing: bool,
    hover: bool,
    position: Option<(i32, i32)>,
    wellness: u64,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            pet: Companion::Mochi,
            size: 160,
            lively: false,
            typing: true,
            hover: true,
            position: None,
            wellness: 0,
        }
    }
}
fn settings_path() -> io::Result<PathBuf> {
    let dir = std::env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(dir).join("MochiRust").join("settings.json"))
}
impl Settings {
    fn load() -> io::Result<Self> {
        let bytes = match fs::read(settings_path()?) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        let config: Self = serde_json::from_slice(&bytes)?;
        if !matches!(config.size, 128 | 160 | 192) || !matches!(config.wellness, 0 | 45 | 60 | 90) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid Mochi settings",
            ));
        }
        Ok(config)
    }
    fn save(&self) -> io::Result<()> {
        let path = settings_path()?;
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn copy_text(dst: &mut [u16], s: &str) {
    dst.fill(0);
    for (to, c) in dst.iter_mut().zip(s.encode_utf16()) {
        *to = c;
    }
    *dst.last_mut().unwrap() = 0;
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            TRAY => {
                match l as u32 {
                    WM_RBUTTONUP => {
                        PostMessageW(hwnd, MENU, 0, 0);
                    }
                    WM_LBUTTONUP => {
                        PostMessageW(hwnd, TOGGLE, 0, 0);
                    }
                    _ => {}
                }
                0
            }
            WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
            WM_ACTIVATEAPP if w == 0 => {
                EndMenu();
                DefWindowProcW(hwnd, msg, w, l)
            }
            WM_EXITMENULOOP => {
                PostMessageW(hwnd, MENU_CLOSED, 0, 0);
                0
            }
            WM_CLOSE => {
                PostQuitMessage(0);
                0
            }
            _ if TASKBAR.get() == Some(&msg) => {
                PostMessageW(hwnd, RESET_TRAY, 0, 0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}

fn keyboard(hwnd: HWND, enabled: bool) -> bool {
    // The only registered device is the keyboard. WM_INPUT itself is enough.
    // No GetRawInputData, scan codes, text conversion, or keyboard history.
    let device = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 6,
        dwFlags: if enabled {
            RIDEV_INPUTSINK
        } else {
            RIDEV_REMOVE
        },
        hwndTarget: if enabled { hwnd } else { null_mut() },
    };
    unsafe { RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0 }
}

fn monitor(p: POINT) -> (RECT, f64) {
    unsafe {
        let m = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut data = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(m, &mut data) == 0 {
            return (
                RECT {
                    left: 0,
                    top: 0,
                    right: GetSystemMetrics(SM_CXSCREEN),
                    bottom: GetSystemMetrics(SM_CYSCREEN),
                },
                1.0,
            );
        }
        let (mut x, mut y) = (96, 96);
        GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        (data.rcWork, (x as f64 / 96.).clamp(1., 4.))
    }
}

fn bitmap(frame: &image::RgbaImage, flip: bool) -> io::Result<HBITMAP> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: frame.width() as i32,
            biHeight: -(frame.height() as i32),
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        let mut ptr = null_mut();
        let bmp = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
        if bmp.is_null() {
            return Err(io::Error::last_os_error());
        }
        // A top-down, 32-bit DIB is tightly packed and has the same dimensions as frame.
        std::ptr::copy_nonoverlapping(frame.as_ptr(), ptr.cast(), frame.len());
        if flip {
            let pixels = std::slice::from_raw_parts_mut(ptr.cast::<u32>(), frame.len() / 4);
            for row in pixels.chunks_exact_mut(frame.width() as usize) {
                row.reverse();
            }
        }
        Ok(bmp)
    }
}

fn paint(hwnd: HWND, pos: POINT, frame: &image::RgbaImage, flip: bool) -> io::Result<()> {
    let size = SIZE {
        cx: frame.width() as i32,
        cy: frame.height() as i32,
    };
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    unsafe {
        let bmp = bitmap(frame, flip)?;
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            let err = io::Error::last_os_error();
            DeleteObject(bmp);
            return Err(err);
        }
        let old = SelectObject(dc, bmp);
        let ok = UpdateLayeredWindow(
            hwnd,
            null_mut(),
            &pos,
            &size,
            dc,
            &POINT::default(),
            0,
            &blend,
            ULW_ALPHA,
        );
        let result = if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        };
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
        result
    }
}

fn tray(hwnd: HWND, icon: HICON, action: u32, message: &str) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
        hIcon: icon,
        uCallbackMessage: TRAY,
        ..Default::default()
    };
    copy_text(
        &mut data.szTip,
        "Desktop pets  •  Click to show or hide. Right-click for controls.",
    );
    if !message.is_empty() {
        data.uFlags |= NIF_INFO;
        copy_text(&mut data.szInfoTitle, "Desktop pets");
        copy_text(&mut data.szInfo, message);
    }
    unsafe { Shell_NotifyIconW(action, &data) != 0 }
}

fn update_pet_menu(menu: HMENU, scene: &Scene, hidden: bool) {
    unsafe {
        let choices = GetSubMenu(menu, 1);
        for (index, pet) in Companion::ALL.into_iter().enumerate() {
            // Windows uses the checkmark column for the portrait. Keep the
            // native checked state and show a separate tick after the breed.
            let selected = pet == scene.who;
            let mark = if selected { "✓" } else { "\u{2003}" };
            let mut text = wide(&format!("{}\t{mark}", pet.label()));
            let info = MENUITEMINFOW {
                cbSize: size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_STRING | MIIM_STATE,
                fState: if selected { MFS_CHECKED } else { MFS_UNCHECKED },
                dwTypeData: text.as_mut_ptr(),
                ..Default::default()
            };
            SetMenuItemInfoW(choices, FIRST_PET as u32 + index as u32, 0, &info);
        }
        let label = |id: u32, text: &str, checked| {
            let flags = if checked { MF_CHECKED } else { MF_STRING };
            ModifyMenuW(menu, id, flags, id as usize, wide(text).as_ptr());
        };
        let name = scene.who.label().split_whitespace().next().unwrap();
        label(
            1,
            &format!("{} {name}", if hidden { "&Show" } else { "&Hide" }),
            false,
        );
        let dog = scene.who.dog();
        label(14, if dog { "Play fetch" } else { "Pounce" }, false);
        label(16, if dog { "Give paw" } else { "Groom" }, false);
        label(3, "Pointer only", scene.pointer_only());
        label(
            20,
            if scene.mouse.is_some() {
                "Stop mouse chase"
            } else {
                "Chase mouse"
            },
            scene.mouse.is_some(),
        );
        for (i, &(lure, name)) in Lure::ALL.iter().enumerate() {
            label(FIRST_LURE as u32 + i as u32, name, scene.lure == Some(lure));
        }
        for (i, &(name, state)) in scene.who.actions().iter().enumerate() {
            label(300 + i as u32, name, state == "laser" && scene.laser);
        }
        label(4, "&Perform", scene.show != 0);
        label(5, "&Nap", matches!(scene.state, "sleep" | "sleep_enter"));
    }
}

// Windows borrows each bitmap until the popup and its submenus are destroyed.
struct PetMenu {
    handle: HMENU,
    portraits: [HBITMAP; Companion::ALL.len()],
}
impl Drop for PetMenu {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.handle);
            for bitmap in self.portraits {
                if !bitmap.is_null() {
                    DeleteObject(bitmap);
                }
            }
        }
    }
}

fn pet_menu(cfg: &Settings, scene: &Scene, hidden: bool, timer: Option<u64>, side: u32) -> PetMenu {
    unsafe {
        let menu = CreatePopupMenu();
        let pets = CreatePopupMenu();
        let sizes = CreatePopupMenu();
        let focus = CreatePopupMenu();
        let wellness = CreatePopupMenu();
        let item = |m, id, label: &str, checked| {
            AppendMenuW(
                m,
                if checked { MF_CHECKED } else { MF_STRING },
                id,
                wide(label).as_ptr(),
            );
        };
        let sub = |m, label: &str| {
            AppendMenuW(menu, MF_POPUP, m as usize, wide(label).as_ptr());
        };
        let line = || {
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
        };
        item(menu, 1, "", false);
        let mut portraits = [null_mut(); Companion::ALL.len()];
        for (i, who) in Companion::ALL.into_iter().enumerate() {
            if who == Companion::Biscuit {
                AppendMenuW(pets, MF_SEPARATOR, 0, null());
            }
            let id = FIRST_PET as u32 + i as u32;
            item(pets, id as usize, "", false);
            let icon = who.portrait(side);
            let Ok(bitmap) = bitmap(&icon, false) else {
                continue;
            };
            portraits[i] = bitmap;
            let info = MENUITEMINFOW {
                cbSize: size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_BITMAP,
                hbmpItem: bitmap,
                ..Default::default()
            };
            SetMenuItemInfoW(pets, id, 0, &info);
        }
        sub(pets, "Choose p&et");
        line();
        item(menu, 2, "&Feed", false);
        // Keep row positions stable when switching between cats and dogs.
        for id in [14, 16] {
            item(menu, id, "", false);
        }
        let chase = CreatePopupMenu();
        for (i, &(lure, name)) in Lure::ALL.iter().enumerate() {
            if lure == Lure::Yarn {
                AppendMenuW(chase, MF_SEPARATOR, 0, null());
            }
            item(chase, FIRST_LURE as usize + i, name, false);
        }
        AppendMenuW(chase, MF_SEPARATOR, 0, null());
        item(chase, 3, "Pointer only", false);
        item(chase, 19, "Stop chasing", false);
        sub(chase, "&Chase cursor");
        item(menu, 4, "", false);
        item(menu, 5, "", false);
        item(menu, 6, "&Walk", false);
        item(menu, 18, "&Jump", false);
        let actions = CreatePopupMenu();
        for i in 0..cfg.pet.actions().len() {
            item(actions, 300 + i, "", false);
        }
        sub(actions, "More &actions");
        item(menu, 20, "Chase mouse", false);
        update_pet_menu(menu, scene, hidden);
        line();
        for (size, name) in [(128, "Small"), (160, "Medium"), (192, "Large")] {
            item(sizes, size, name, cfg.size == size as i32);
        }
        sub(sizes, "Si&ze");
        item(menu, 7, "&Lively activity", cfg.lively);
        item(menu, 8, "React to &typing", cfg.typing);
        item(menu, 17, "Catch nearby cursor", cfg.hover);
        line();
        if let Some(ms) = timer {
            item(
                focus,
                9,
                &format!(
                    "Stop timer  ({:02}:{:02} left)",
                    ms / 60000,
                    (ms / 1000) % 60
                ),
                false,
            );
        }
        for mins in [15, 25, 50] {
            item(focus, mins, &format!("Focus for {mins} min"), false);
        }
        item(focus, 10, "Take a 5 min break", false);
        sub(focus, "F&ocus timer");
        for mins in [0, 45, 60, 90] {
            let label = if mins == 0 {
                "Off".into()
            } else {
                format!("Every {mins} min")
            };
            item(wellness, 200 + mins, &label, cfg.wellness == mins as u64);
        }
        sub(wellness, "&Water and stretch reminders");
        line();
        item(menu, 11, "Bring &here", false);
        item(menu, 12, "How to pla&y", false);
        item(menu, 13, "&Quit", false);
        PetMenu {
            handle: menu,
            portraits,
        }
    }
}

fn popup(
    hwnd: HWND,
    p: POINT,
    cfg: &Settings,
    scene: &Scene,
    hidden: bool,
    timer: Option<u64>,
) -> Option<PetMenu> {
    unsafe {
        let side = (32. * monitor(p).1).round() as u32;
        let popup = pet_menu(cfg, scene, hidden, timer, side);
        let menu = popup.handle;
        let info = MENUINFO {
            cbSize: size_of::<MENUINFO>() as u32,
            fMask: MIM_STYLE | MIM_APPLYTOSUBMENUS,
            dwStyle: MNS_MODELESS,
            ..Default::default()
        };
        SetForegroundWindow(hwnd);
        let mut avoid = TPMPARAMS {
            cbSize: size_of::<TPMPARAMS>() as u32,
            ..Default::default()
        };
        GetWindowRect(hwnd, &mut avoid.rcExclude);
        if SetMenuInfo(menu, &info) == 0
            || TrackPopupMenuEx(menu, TPM_RIGHTBUTTON, p.x, p.y, hwnd, &avoid) == 0
        {
            return None;
        }
        Some(popup)
    }
}

// Use the actual release point for the two pickers. Only pet selection
// keeps the menu open. Other commands use the native menu procedure.
fn menu_pick(menu: HMENU, msg: &MSG) -> Option<i32> {
    unsafe {
        let choices = GetSubMenu(menu, 1);
        let id = match msg.message {
            WM_LBUTTONUP | WM_RBUTTONUP => {
                let mut point = POINT {
                    x: msg.lParam as i16 as i32,
                    y: (msg.lParam >> 16) as i16 as i32,
                };
                if ClientToScreen(msg.hwnd, &mut point) == 0 {
                    return None;
                }
                let picker = SendMessageW(msg.hwnd, MN_GETHMENU, 0, 0) as HMENU;
                if picker.is_null() || (picker != choices && picker != GetSubMenu(menu, 6)) {
                    return None;
                }
                let row = MenuItemFromPoint(null_mut(), picker, point);
                if row < 0 {
                    return None;
                }
                GetMenuItemID(picker, row) as i32
            }
            WM_KEYDOWN if msg.wParam == VK_RETURN as usize => (FIRST_PET..=LAST_PET)
                .find(|&id| GetMenuState(choices, id as u32, MF_BYCOMMAND) & MF_HILITE != 0)?,
            _ => return None,
        };
        matches!(id, FIRST_PET..=LAST_PET | FIRST_LURE..=LAST_LURE | 3 | 19).then_some(id)
    }
}

fn toy(size: i32, laser: bool) -> image::RgbaImage {
    let d = (size / 8) as u32;
    image::RgbaImage::from_fn(d, d, |x, y| {
        let unit = |i: u32| (2. * i as f32 + 1.) / d as f32 - 1.;
        let (x, y) = (unit(x), unit(y));
        let r = x.hypot(y);
        if r > 1. {
            return image::Rgba([0; 4]);
        }
        if laser {
            let alpha = (255. * ((1. - r) * 1.8).min(1.)) as u8;
            return image::Rgba(if r < 0.23 {
                [212, 228, 255, 255]
            } else {
                [alpha / 6, alpha / 16, alpha, alpha]
            });
        }
        let seam = ((x.abs() - 1.25).hypot(y) - 0.82).abs() < 0.065;
        let color = if r > 0.88 {
            [29., 101., 85.]
        } else if seam {
            [212., 255., 252.]
        } else {
            [18., 240., 213.]
        };
        let light = (1. - 0.25 * r * r - 0.18 * (x + y)).min(1.);
        image::Rgba([
            (color[0] * light) as u8,
            (color[1] * light) as u8,
            (color[2] * light) as u8,
            255,
        ])
    })
}

fn run(hwnd: HWND, icon: HICON) -> io::Result<()> {
    let mut cfg = Settings::load()?;
    let mut scene = Scene::new(cfg.pet, cfg.lively);
    let (work, _) = monitor(POINT::default());
    let (x0, y0) = cfg
        .position
        .unwrap_or((work.right - 260, work.bottom - 210));
    let mut pos = POINT { x: x0, y: y0 };
    let (mut bounds, mut scale) = monitor(pos);
    let mut sheet = Sheet::load((cfg.size as f64 * scale).round() as i32, cfg.pet);
    let mut ball: HWND = null_mut();
    let mut last_toy = None;
    let mut menu: Option<PetMenu> = None;
    let mut x = pos.x as f64;
    let mut last_frame = String::new();
    let mut last_flip = false;
    let mut last_pos = POINT {
        x: i32::MIN,
        y: i32::MIN,
    };
    let mut last_cursor = POINT::default();
    let mut press: Option<(POINT, POINT, u64, &'static str)> = None;
    let mut timer: Option<u64> = None;
    let mut wellness_at = cfg.wellness * 60000;
    let mut water = true;
    let mut hidden = false;
    let mut last_tick = 0;
    let mut next_display = 0;
    let mut interval = 0;
    let started = Instant::now();
    let notify = |text: &str| {
        tray(hwnd, icon, NIM_MODIFY, text);
    };
    let listen = |enabled| {
        if !keyboard(hwnd, enabled) && enabled {
            notify("Typing reactions are unavailable on this desktop.");
        }
    };
    let mut has_tray = tray(hwnd, icon, NIM_ADD, "");
    if cfg.typing {
        listen(true);
    }
    let mut msg = MSG::default();
    // Paint once before the first ShowWindow so there is no opaque startup flash.
    let mut first = true;
    unsafe {
        loop {
            if !first {
                match GetMessageW(&mut msg, null_mut(), 0, 0) {
                    -1 => return Err(io::Error::last_os_error()),
                    0 => break,
                    _ => {}
                }
                if let Some(popup) = &menu {
                    if msg.message == WM_KEYDOWN && msg.wParam == VK_ESCAPE as usize {
                        EndMenu();
                        continue;
                    }
                    if let Some(id) = menu_pick(popup.handle, &msg) {
                        if (FIRST_PET..=LAST_PET).contains(&id) {
                            InvalidateRect(msg.hwnd, null(), 0);
                        } else {
                            EndMenu();
                        }
                        msg.hwnd = hwnd;
                        msg.message = WM_COMMAND;
                        msg.wParam = id as usize;
                        msg.lParam = 0;
                    } else if msg.hwnd == hwnd
                        && matches!(msg.message, WM_LBUTTONDOWN | WM_RBUTTONDOWN | TOGGLE)
                    {
                        EndMenu();
                    }
                }
                if msg.hwnd != hwnd {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                    continue;
                }
            }
            let mut now = started.elapsed().as_millis() as u64;
            let mut cursor = last_cursor;
            let cursor_available = GetCursorPos(&mut cursor) != 0;
            let mut save = false;
            match msg.message {
                WM_INPUT => {
                    if cfg.typing && !hidden && menu.is_none() && press.is_none() {
                        scene.typing(now);
                    }
                    DispatchMessageW(&msg);
                    continue;
                }
                WM_LBUTTONDOWN if !hidden => {
                    let zone = scene.zone(
                        (cursor.x - last_pos.x) as f64 * 512. / sheet.size as f64,
                        (cursor.y - last_pos.y) as f64 * 512. / sheet.size as f64,
                    );
                    scene.cancel(now);
                    press = Some((cursor, last_pos, now, zone));
                    SetCapture(hwnd);
                }
                WM_RBUTTONUP | MENU => {
                    if menu.is_none() {
                        menu = popup(
                            hwnd,
                            cursor,
                            &cfg,
                            &scene,
                            hidden,
                            timer.map(|t| t.saturating_sub(now)),
                        );
                    } else {
                        EndMenu();
                    }
                    continue;
                }
                MENU_CLOSED => {
                    menu = None;
                    continue;
                }
                WM_COMMAND | TOGGLE if msg.lParam == 0 => {
                    let action = if msg.message == TOGGLE {
                        1
                    } else {
                        msg.wParam as i32
                    };
                    if action == 0 {
                        continue;
                    }
                    if action == 13 {
                        break;
                    }
                    if action == 12 {
                        let mouse = if cfg.pet == Companion::Tom {
                            "Jerry"
                        } else {
                            "Poppy"
                        };
                        let tips = if cfg.pet.dog() {
                            "Tap a paw to shake. Double-tap the head for a play bow or the belly for a roll. Try Play fetch to throw a tennis ball."
                        } else {
                            "Double-tap the head to jump, the body to roll or the paws to swat."
                        };
                        MessageBoxW(
                            hwnd,
                            wide(&format!("{tips}\n\nChoose Chase mouse to chase {mouse} along the bottom of the screen. Click your pet to stop.\n\nChoose Chase cursor and pick a treat or toy. Move the mouse to lead your pet. Pause to let it catch the item, then move away for another round. Click the pet to stop.\n\nHover above your pet for a jump. Hold its head to pet it. Drag to move. Right-click to switch pets. Click the tray icon to hide or show.\n\nTyping reactions use activity only. No key values are read.")).as_ptr(),
                            wide(cfg.pet.label()).as_ptr(),
                            MB_OK | MB_ICONINFORMATION,
                        );
                        continue;
                    }
                    if press.take().is_some() {
                        ReleaseCapture();
                    }
                    if action == 1 && !hidden && !has_tray {
                        MessageBoxW(
                            hwnd,
                            w!("The system tray is unavailable. Your pet will stay visible."),
                            w!("Mochi"),
                            MB_OK,
                        );
                        continue;
                    }
                    let was_hidden = hidden;
                    if action == 1 {
                        hidden = !hidden;
                    } else if matches!(action, 2..=6 | 11 | 14 | 16 | 18 | 20 | FIRST_PET..=LAST_PET | 300..=307 | FIRST_LURE..=LAST_LURE)
                    {
                        hidden = false;
                    }
                    if hidden != was_hidden {
                        scene.cancel(now);
                        ShowWindow(hwnd, if hidden { SW_HIDE } else { SW_SHOWNOACTIVATE });
                    }
                    scene.last_input = now;
                    match action {
                        FIRST_PET..=LAST_PET => {
                            let who = Companion::ALL[(action - FIRST_PET) as usize];
                            if who != cfg.pet {
                                cfg.pet = who;
                                sheet = Sheet::load(sheet.size, who);
                                let quiet = scene.quiet;
                                scene = Scene::new(who, cfg.lively);
                                scene.quiet = quiet;
                                now = started.elapsed().as_millis() as u64;
                                scene.cancel(now);
                                last_frame.clear();
                                SetWindowTextW(hwnd, wide(who.label()).as_ptr());
                            }
                            if let Some(popup) = &menu {
                                update_pet_menu(popup.handle, &scene, hidden);
                            }
                        }
                        14 if !cfg.pet.dog() => {
                            scene.cancel(now);
                            scene.play("pounce", now);
                        }
                        14 => scene.fetch(
                            now,
                            x,
                            bounds.left as f64,
                            (bounds.right - sheet.size) as f64,
                            scale,
                        ),
                        300..=307 => scene.action((action - 300) as usize, now),
                        FIRST_LURE..=LAST_LURE => {
                            scene.start_chase(Lure::ALL[(action - FIRST_LURE) as usize].0, now);
                        }
                        19 if scene.chase => scene.cancel(now),
                        20 => {
                            let size = sheet.size as f64;
                            scene.toggle_mouse(
                                now,
                                (x - bounds.left as f64) / size + 0.5,
                                (bounds.right - bounds.left) as f64 / size,
                            );
                        }
                        16 => {
                            scene.cancel(now);
                            scene.play(if cfg.pet.dog() { "shake" } else { "idle_groom" }, now);
                        }
                        2 => scene.feed(now),
                        3 => {
                            let on = !scene.pointer_only();
                            scene.cancel(now);
                            scene.chase = on;
                        }
                        4 => {
                            if scene.show == 0 {
                                scene.perform(now)
                            } else {
                                scene.cancel(now)
                            }
                        }
                        5 => {
                            let wake = matches!(scene.state, "sleep" | "sleep_enter");
                            scene.cancel(now);
                            scene.play(if wake { "wake" } else { "sleep_enter" }, now);
                        }
                        6 => {
                            scene.cancel(now);
                            scene.direction = if cursor.x < pos.x + sheet.size / 2 {
                                -1
                            } else {
                                1
                            };
                            scene.play("walk", now);
                        }
                        7 => {
                            cfg.lively = !cfg.lively;
                            scene.lively = cfg.lively;
                        }
                        8 => cfg.typing = !cfg.typing,
                        17 => cfg.hover = !cfg.hover,
                        18 => {
                            scene.cancel(now);
                            scene.play("jump", now);
                        }
                        9 | 10 | 15 | 25 | 50 => {
                            scene.cancel(now);
                            scene.quiet = action >= 15;
                            timer = if action == 9 {
                                None
                            } else {
                                Some(
                                    now + if action == 10 {
                                        300000
                                    } else {
                                        action as u64 * 60000
                                    },
                                )
                            };
                            wellness_at = now + cfg.wellness * 60000;
                            scene.play(if scene.quiet { "sit" } else { "stretch" }, now);
                        }
                        11 => {
                            pos = POINT {
                                x: cursor.x - sheet.size / 2,
                                y: cursor.y - sheet.size / 2,
                            };
                            x = pos.x as f64;
                            next_display = 0;
                            scene.cancel(now);
                        }
                        128 | 160 | 192 => {
                            cfg.size = action;
                            next_display = 0;
                        }
                        200 | 245 | 260 | 290 => {
                            cfg.wellness = (action - 200) as u64;
                            wellness_at = now + cfg.wellness * 60000;
                        }
                        _ => {}
                    }
                    if action == 8 || was_hidden != hidden {
                        listen(cfg.typing && !hidden);
                    }
                    save = true;
                    last_cursor = cursor;
                    last_tick = now;
                    if hidden {
                        if !ball.is_null() {
                            ShowWindow(ball, SW_HIDE);
                        }
                        SetTimer(hwnd, 1, 1000, None);
                        interval = 1000;
                        if let Err(e) = cfg.save() {
                            notify(&format!("Could not save settings. {e}"));
                        }
                    }
                }
                RESET_TRAY => {
                    has_tray = tray(hwnd, icon, NIM_ADD, "");
                    if !has_tray && hidden {
                        PostMessageW(hwnd, TOGGLE, 0, 0);
                    }
                    continue;
                }
                WM_TIMER | WM_LBUTTONUP | WM_NULL => {}
                _ => {
                    DispatchMessageW(&msg);
                    continue;
                }
            }
            if timer.is_some_and(|end| now >= end) {
                notify(if scene.quiet {
                    "Focus complete. Time for a break!"
                } else {
                    "Break complete. Ready to focus?"
                });
                timer = None;
                scene.quiet = false;
                wellness_at = now + cfg.wellness * 60000;
                if !hidden && press.is_none() {
                    scene.cancel(now);
                    scene.play("happy", now);
                }
            }
            if hidden {
                continue;
            }
            if cfg.wellness > 0
                && timer.is_none()
                && now >= wellness_at
                && scene.state == "idle"
                && press.is_none()
                && !scene.chase
                && scene.show == 0
            {
                notify(if water {
                    "Time for some water."
                } else {
                    "Time for a stretch."
                });
                scene.play(if water { "idle_look" } else { "stretch" }, now);
                water = !water;
                wellness_at = now + cfg.wellness * 60000;
            }
            if cursor.x != last_cursor.x || cursor.y != last_cursor.y {
                if press.is_none()
                    && scene.show == 0
                    && matches!(scene.state, "sleep" | "sleep_enter")
                {
                    scene.play("wake", now);
                }
                scene.last_input = now;
                last_cursor = cursor;
            }
            let dt = (now.saturating_sub(last_tick).min(80) as f64) / 1000.;
            last_tick = now;
            let size = sheet.size as f64;
            let edge = if cursor.x < bounds.left + sheet.size {
                -1
            } else if cursor.x > bounds.right - sheet.size {
                1
            } else {
                0
            };
            scene.hover(
                now,
                (cursor.x as f64 - x) / size - 0.5,
                (cursor.y - pos.y) as f64 / size - 0.5,
                cursor_available
                    && (cfg.hover || scene.pointer_only())
                    && menu.is_none()
                    && press.is_none(),
                edge,
            );
            let room = if scene.direction < 0 {
                x - bounds.left as f64
            } else {
                (bounds.right - sheet.size) as f64 - x
            };
            x += scene.jump_step(now, room / size) * size;
            let mut toy_pos = None;
            let mut item = None;
            let mut mouse_frame = None;
            if let Some((down, origin, t, zone)) = press {
                let dx = cursor.x - down.x;
                let dy = cursor.y - down.y;
                if scene.state != "drag" && (dx as f64).hypot(dy as f64) >= 8. * scale {
                    scene.play("drag", now);
                }
                if scene.state == "drag" {
                    x = (origin.x + dx) as f64;
                    pos.y = origin.y + dy;
                } else if zone == "head" && now - t >= 300 && scene.state != "petting" {
                    scene.play("petting", now);
                }
                if msg.message == WM_LBUTTONUP
                    || (now > t + 50 && GetAsyncKeyState(VK_LBUTTON as i32) >= 0)
                {
                    press = None;
                    ReleaseCapture();
                    scene.last_input = now;
                    match scene.state {
                        "drag" => {
                            scene.play("fall", now);
                            next_display = 0;
                            save = true;
                        }
                        "petting" => scene.play("petting_happy", now),
                        _ => scene.tap(zone, now),
                    }
                }
            } else if let Some(mouse) = scene.mouse.as_mut() {
                // Both sprites stand on rcWork.bottom, above the taskbar.
                // Only the pet's temporary jump offset can lift it off that line.
                let width = (bounds.right - bounds.left) as f64 / size;
                let ax = mouse.step(now, dt, width, scene.caught.is_some());
                let dx = ax - 0.5 - (x - bounds.left as f64) / size;
                if scene.state != "jump" && (ax < 1. || ax > width - 1.) {
                    scene.direction = if ax < 1. { -1 } else { 1 };
                }
                pos.y = bounds.bottom - sheet.size;
                x += scene.pursue(now, dt, dx, 0.25, sheet.size).0 * size;
                let mouse = scene.mouse.as_ref().unwrap();
                mouse_frame = Some((mouse.frame(now, scene.caught.is_some()), mouse.right));
                toy_pos = Some(POINT {
                    x: bounds.left + (ax * size).round() as i32 - sheet.size / 4,
                    y: bounds.bottom - sheet.size / 2,
                });
            } else if let Some(lure) = scene.lure {
                if cursor_available && menu.is_none() {
                    let (cx, cy) = (x + size / 2., pos.y as f64 + size / 2.);
                    // Centre the item on the pointer tip, keeping its radius on screen.
                    let pad = size * 0.16;
                    let left = bounds.left as f64 + pad;
                    let top = bounds.top as f64 + pad;
                    let ax = (cursor.x as f64).clamp(left, (bounds.right as f64 - pad).max(left));
                    let ay = (cursor.y as f64).clamp(top, (bounds.bottom as f64 - pad).max(top));
                    let (dx, dy) = ((ax - cx) / size, (ay - cy) / size);
                    if edge != 0 && scene.state != "jump" && scene.caught.is_none() {
                        scene.direction = edge;
                    }
                    let (mx, my) = scene.pursue(now, dt, dx, dy, sheet.size);
                    x += mx * size;
                    pos.y += (my * size).round() as i32;
                    if let Some((ox, oy, fraction)) = scene.lure_pose(now, dx, dy, sheet.size) {
                        let diameter = (fraction * size).round().max(1.) as i32;
                        item = Some((lure.frame(now), diameter as u32));
                        toy_pos = Some(POINT {
                            x: (cx + ox * size).round() as i32 - diameter / 2,
                            y: (cy + oy * size).round() as i32 - diameter / 2,
                        });
                    }
                }
            } else if matches!(scene.state, "retrieve" | "carry") {
                let (next, airborne) = scene.fetch_step(now);
                x = next;
                toy_pos = airborne.map(|(bx, lift)| POINT {
                    x: bx.round() as i32 + sheet.size * 7 / 16,
                    y: pos.y + sheet.size * 13 / 16 - (lift * scale) as i32,
                });
            } else if scene.laser {
                let size = sheet.size;
                let (mut aim_x, mut aim_y) = (cursor.x, cursor.y);
                // The light darts around the pointer, giving a stationary mouse a moving target.
                let t = now as f64 / 1000.;
                aim_x += (scale * 94. * (t * 2.6).sin()) as i32;
                aim_y += (scale * 42. * (t * 4.1).sin()) as i32;
                let pad = size / 16;
                aim_x = aim_x.clamp(
                    bounds.left + pad,
                    (bounds.right - pad).max(bounds.left + pad),
                );
                aim_y = aim_y.clamp(
                    bounds.top + pad,
                    (bounds.bottom - pad).max(bounds.top + pad),
                );
                toy_pos = Some(POINT {
                    x: aim_x - pad,
                    y: aim_y - pad,
                });
                let tx =
                    (aim_x - size / 2).clamp(bounds.left, (bounds.right - size).max(bounds.left));
                let ty =
                    (aim_y - size / 2).clamp(bounds.top, (bounds.bottom - size).max(bounds.top));
                let dx = tx as f64 - x;
                let dy = (ty - pos.y) as f64;
                if dx.abs() >= 8. * scale {
                    scene.direction = if dx > 0. { 1 } else { -1 };
                }
                let d = dx.hypot(dy);
                let step = scene.tick(now, d / scale) * dt.min(0.05) * scale;
                let fraction = (step / d.max(1.)).min(1.);
                x += dx * fraction;
                pos.y += (dy * fraction).round() as i32;
            } else {
                x += scene.tick(now, 0.) * dt * scale;
            }
            if let Some(p) = toy_pos {
                if ball.is_null() {
                    ball = CreateWindowExW(
                        WS_EX_LAYERED
                            | WS_EX_NOACTIVATE
                            | WS_EX_TRANSPARENT
                            | WS_EX_TOOLWINDOW
                            | WS_EX_TOPMOST,
                        w!("STATIC"),
                        null(),
                        WS_POPUP | WS_DISABLED,
                        0,
                        0,
                        1,
                        1,
                        hwnd,
                        null_mut(),
                        GetModuleHandleW(null()),
                        null(),
                    );
                }
                if ball.is_null() {
                    scene.cancel(now);
                    notify("Windows could not display the toy.");
                } else {
                    let key = (item, scene.laser, sheet.size, mouse_frame);
                    if last_toy != Some(key) {
                        let image = match (mouse_frame, item) {
                            (Some((frame, _)), _) => {
                                Mouse::image(cfg.pet, frame, sheet.size as u32 / 2)
                            }
                            (_, Some((frame, size))) => Lure::image(frame, size),
                            _ => toy(sheet.size, scene.laser),
                        };
                        paint(ball, p, &image, mouse_frame.is_some_and(|(_, right)| right))?;
                        last_toy = Some(key);
                    }
                    SetWindowPos(
                        ball,
                        HWND_TOPMOST,
                        p.x,
                        p.y,
                        0,
                        0,
                        SWP_SHOWWINDOW | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            } else if !ball.is_null() {
                DestroyWindow(ball);
                ball = null_mut();
                last_toy = None;
            }
            if now >= next_display && press.is_none() {
                let center = POINT {
                    x: (x + sheet.size as f64 / 2.) as i32,
                    y: pos.y.saturating_add(sheet.size / 2),
                };
                (bounds, scale) = monitor(center);
                let size = (cfg.size as f64 * scale).round() as i32;
                if size != sheet.size {
                    x += (sheet.size - size) as f64 / 2.;
                    pos.y = pos.y.saturating_add(sheet.size - size);
                    sheet = Sheet::load(size, cfg.pet);
                    last_frame.clear();
                }
                next_display = now + 1000;
            }
            if press.is_none() {
                let left = bounds.left as f64;
                let right = (bounds.right - sheet.size).max(bounds.left) as f64;
                if x < left || x > right {
                    x = x.clamp(left, right);
                    if scene.state != "jump" {
                        scene.direction = if x == left { 1 } else { -1 };
                    }
                    if scene.state == "walk"
                        && !cfg.pet.dog()
                        && !scene.chase
                        && scene.show == 0
                        && fastrand::f64() < 0.18
                    {
                        scene.play("climb", now);
                    }
                }
                pos.y = pos
                    .y
                    .clamp(bounds.top, (bounds.bottom - sheet.size).max(bounds.top));
            }
            pos.x = x.round() as i32;
            if save {
                cfg.position = Some((pos.x, pos.y));
                if let Err(e) = cfg.save() {
                    notify(&format!("Could not save settings. {e}"));
                }
            }
            let frame = scene.frame(now);
            let flipped = scene.flipped();
            let (rx, ry) = scene.reach_offset(now, sheet.size);
            // Only the temporary reach can cross the work area. Clamping the
            // entire transparent window here would pull the paw off the tip.
            let jump = scene.state == "jump";
            let draw = POINT {
                x: pos.x + rx,
                y: (pos.y + ry - (scene.lift(now) * scale).round() as i32).clamp(
                    (bounds.top - if jump { sheet.size * 2 / 3 } else { 0 }).min(pos.y),
                    (bounds.bottom - sheet.size).max(pos.y),
                ),
            };
            if frame != last_frame || flipped != last_flip {
                paint(hwnd, draw, &sheet.frames[frame], flipped)?;
                last_frame = frame.into();
                last_flip = flipped;
            } else if draw.x != last_pos.x || draw.y != last_pos.y {
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    draw.x,
                    draw.y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            last_pos = draw;
            if first {
                SetWindowTextW(hwnd, wide(cfg.pet.label()).as_ptr());
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                first = false;
            }
            let delay = if press.is_some()
                || scene.chase
                || matches!(
                    scene.state,
                    "walk"
                        | "crawl"
                        | "run"
                        | "retrieve"
                        | "carry"
                        | "jump"
                        | "pounce"
                        | "swat"
                        | "shake"
                        | "belly"
                ) {
                16
            } else if scene.state == "sleep" {
                125
            } else {
                50
            };
            if delay != interval {
                if SetTimer(hwnd, 1, delay, None) == 0 {
                    return Err(io::Error::last_os_error());
                }
                interval = delay;
            }
        }
    }
    cfg.position = Some((pos.x, pos.y));
    cfg.save()
}
fn window(icon: HICON) -> io::Result<HWND> {
    unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            lpszClassName: CLASS,
            hInstance: GetModuleHandleW(null()),
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            hIcon: icon,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(io::Error::last_os_error());
        }
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            CLASS,
            w!("Mochi"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            class.hInstance,
            null(),
        );
        if hwnd.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(hwnd)
        }
    }
}

fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let existing = FindWindowW(CLASS, null());
        if !existing.is_null() {
            PostMessageW(
                existing,
                if IsWindowVisible(existing) == 0 {
                    TOGGLE
                } else {
                    MENU
                },
                0,
                0,
            );
            return;
        }
        TASKBAR.get_or_init(|| RegisterWindowMessageW(w!("TaskbarCreated")));
        let icon =
            CreateIconFromResourceEx(ICON.as_ptr(), ICON.len() as u32, 1, 0x30000, 32, 32, 0);
        let result = window(icon).and_then(|hwnd| {
            let result = run(hwnd, icon);
            tray(hwnd, icon, NIM_DELETE, "");
            DestroyWindow(hwnd);
            result
        });
        DestroyIcon(icon);
        if let Err(e) = result {
            MessageBoxW(
                null_mut(),
                wide(&format!("Mochi could not continue.\n{e}")).as_ptr(),
                w!("Mochi"),
                MB_ICONERROR,
            );
        }
    }
}

#[test]
fn hidden_window_renders() {
    unsafe {
        let icon =
            CreateIconFromResourceEx(ICON.as_ptr(), ICON.len() as u32, 1, 0x30000, 32, 32, 0);
        assert!(!icon.is_null());
        let hwnd = window(icon).unwrap();
        let sheet = Sheet::load(128, Companion::Mochi);
        let frame = &sheet.frames["walk_1"];
        paint(hwnd, POINT { x: 10, y: 10 }, frame, false).unwrap();
        paint(hwnd, POINT { x: 15, y: 20 }, frame, true).unwrap();
        let mut rect = RECT::default();
        assert_ne!(GetWindowRect(hwnd, &mut rect), 0);
        assert_eq!(
            (rect.left, rect.top, rect.right, rect.bottom),
            (15, 20, 143, 148)
        );
        assert_eq!(IsWindowVisible(hwnd), 0);
        let mut cfg: Settings =
            serde_json::from_str(r#"{"size":128,"typing":false,"position":[40,80]}"#).unwrap();
        assert_eq!(cfg.pet, Companion::Mochi);
        assert!(cfg.hover);
        cfg.hover = false;
        let popup = pet_menu(&cfg, &Scene::new(cfg.pet, false), false, None, 40);
        let menu = popup.handle;
        let choices = GetSubMenu(menu, 1);
        assert_eq!(GetMenuItemCount(choices), Companion::ALL.len() as i32 + 1);
        let chase = GetSubMenu(menu, 6);
        for (i, &(lure, _)) in Lure::ALL.iter().enumerate() {
            let mut scene = Scene::new(cfg.pet, false);
            scene.start_chase(lure, 0);
            update_pet_menu(menu, &scene, false);
            for id in FIRST_LURE..=LAST_LURE {
                let state = GetMenuState(chase, id as u32, MF_BYCOMMAND);
                assert_ne!(state, u32::MAX);
                assert_eq!(state & MF_CHECKED != 0, id == FIRST_LURE + i as i32);
            }
        }
        let mut race = Scene::new(cfg.pet, false);
        race.toggle_mouse(0, 2., 8.);
        update_pet_menu(menu, &race, false);
        assert_eq!(
            GetMenuState(menu, 20, MF_BYCOMMAND) & MF_CHECKED,
            MF_CHECKED
        );
        for who in [Companion::Pip, Companion::Tom] {
            for i in 0..8 {
                let sprite = Mouse::image(who, i, 80);
                assert!(sprite.pixels().filter(|p| p[3] > 180).count() > 420);
                paint(hwnd, POINT::default(), &sprite, i % 2 == 1).unwrap();
            }
        }
        for i in 0..9 {
            let sprite = Lure::image(i, 48);
            let body = sprite.pixels().filter(|p| p[3] > 190).count();
            assert!((250..1600).contains(&body), "item {i}: {body}");
            assert_eq!(sprite[(0, 0)][3], 0);
            paint(hwnd, POINT::default(), &sprite, false).unwrap();
        }
        for (index, pet) in Companion::ALL.into_iter().enumerate() {
            cfg.pet = pet;
            let restored: Settings =
                serde_json::from_slice(&serde_json::to_vec(&cfg).unwrap()).unwrap();
            assert_eq!(restored.pet, pet);
            assert!(!restored.typing);
            assert!(!restored.hover);
            assert_eq!(restored.position, Some((40, 80)));
            let mut scene = Scene::new(pet, cfg.lively);
            update_pet_menu(menu, &scene, false);
            assert_eq!(GetSubMenu(menu, 1), choices);
            let mut info = MENUITEMINFOW {
                cbSize: size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_BITMAP,
                ..Default::default()
            };
            assert_ne!(
                GetMenuItemInfoW(choices, FIRST_PET as u32 + index as u32, 0, &mut info),
                0
            );
            assert!(!info.hbmpItem.is_null());
            assert_eq!(info.hbmpItem, popup.portraits[index]);
            for id in FIRST_PET..=LAST_PET {
                let state = GetMenuState(choices, id as u32, MF_BYCOMMAND);
                assert_ne!(state, u32::MAX);
                let selected = id == FIRST_PET + index as i32;
                assert_eq!(state & MF_CHECKED != 0, selected);
                let mut text = [0; 64];
                let n = GetMenuStringW(choices, id as u32, text.as_mut_ptr(), 64, MF_BYCOMMAND);
                let text = String::from_utf16_lossy(&text[..n as usize]);
                assert!(text.starts_with(Companion::ALL[(id - FIRST_PET) as usize].label()));
                assert_eq!(text.ends_with('✓'), selected);
            }
            let mut label = [0u16; 32];
            assert_ne!(GetMenuState(menu, 18, MF_BYCOMMAND), u32::MAX);
            let actions = GetSubMenu(menu, 11);
            for (i, &(text, _)) in pet.actions().iter().enumerate() {
                let len = GetMenuStringW(
                    actions,
                    300 + i as u32,
                    label.as_mut_ptr(),
                    32,
                    MF_BYCOMMAND,
                );
                assert_eq!(String::from_utf16_lossy(&label[..len as usize]), text);
            }
            let len = GetMenuStringW(menu, 14, label.as_mut_ptr(), 32, MF_BYCOMMAND);
            assert_eq!(
                String::from_utf16_lossy(&label[..len as usize]),
                if pet.dog() { "Play fetch" } else { "Pounce" }
            );
            let extra;
            let images = if pet == Companion::Mochi {
                &sheet
            } else {
                extra = Sheet::load(128, pet);
                for f in extra.frames.values() {
                    paint(hwnd, POINT::default(), f, false).unwrap();
                }
                &extra
            };
            scene.hover(0, 0.75, -0.9, true, 0);
            scene.hover(300, 0.75, -0.9, true, 0);
            let mut base_x = 300.;
            for now in [300, 700, 1200] {
                base_x += scene.jump_step(now, 3.) * 128.;
                scene.tick(now, 0.);
                let (dx, dy) = scene.reach_offset(now, 128);
                let location = POINT {
                    x: base_x.round() as i32 + dx,
                    y: 300 + dy,
                };
                paint(
                    hwnd,
                    location,
                    &images.frames[scene.frame(now)],
                    scene.flipped(),
                )
                .unwrap();
                assert_ne!(GetWindowRect(hwnd, &mut rect), 0);
                if now == 700 {
                    assert!(rect.left > 300 && rect.top < 210);
                } else if now == 1200 {
                    assert!(rect.left > 300 && rect.top == 300);
                } else {
                    assert_eq!((rect.left, rect.top), (300, 300));
                }
            }
        }
        drop(popup);
        for laser in [true, false] {
            paint(hwnd, POINT::default(), &toy(128, laser), false).unwrap();
        }
        assert_eq!(IsWindowVisible(hwnd), 0);
        DestroyWindow(hwnd);
        DestroyIcon(icon);
    }
}
