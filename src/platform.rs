//! Windows shell. The owner thread creates and destroys every HWND and GDI object.
//! The window procedure never borrows the scene, even inside a nested menu loop.
use crate::Scene;
use deskroach::Species;
use rayon::prelude::*;
use std::{
    cell::Cell,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, Threading::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};

const CONTROL: PCWSTR = w!("DeskRoach.Control.1");
const TEST_CONTROL: PCWSTR = w!("DeskRoach.Control.1.Test");
const SPRITE: PCWSTR = w!("DeskRoach.Sprite.1");
const WEB: PCWSTR = w!("DeskRoach.Web.1");
const STOP: PCWSTR = w!("Local\\DeskRoach.Quit.618120C8-4AB7-4D14-BF1B-05FBB5189F10");
const TRAY: u32 = WM_APP + 1;
const ACTION: u32 = WM_APP + 2;
const POPUP: usize = 5;
const DEADLINE: usize = 7;
const HOTKEY: i32 = 1;
const PAUSE: usize = 1;
const FLEE: usize = 2;
const SCATTER: usize = 3;
const EXIT: usize = 4;
const BREEDING: usize = 6;
const PAIR_NOW: usize = 7;
const ACROSS_SCREENS: usize = 8;
const AGING: usize = 9;
const FEEDING: usize = 10;
const EXPIRE_ONE: usize = 11;
const CLEAR_REMAINS: usize = 12;
const AUTO_WEB: usize = 13;
const WEAVE_NOW: usize = 14;
const CLEAR_WEB: usize = 15;
const PREDATION: usize = 16;
const RELEASE_FLY: usize = 17;
const KIND: usize = 400;
const MIX: usize = 404;
const ADD: usize = 410;
const COUNT: usize = 100;
const SIZE_BASE: usize = 200;
const LIMIT_BASE: usize = 300;
const SCALES: [f32; 3] = [0.7, 1.0, 1.5];
const LIMITS: [usize; 3] = [6, 12, 24];

thread_local! {
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
    static REFRESH_TRAY: Cell<bool> = const { Cell::new(false) };
    static REFRESH_MONITOR: Cell<bool> = const { Cell::new(false) };
    static CONTROLLER: Cell<HWND> = const { Cell::new(null_mut()) };
}

fn error(what: &str) -> String {
    format!("{what} ({})", std::io::Error::last_os_error())
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => return HTTRANSPARENT as isize,
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as isize,
        TRAY | WM_COMMAND => {
            // Forward both synchronous and queued callbacks to the outer loop.
            let action = match (msg, lp as u32) {
                (TRAY, WM_LBUTTONUP) => PAUSE,
                (TRAY, WM_RBUTTONUP) => POPUP,
                (WM_COMMAND, 0) => wp & 0xffff,
                _ => return 0,
            };
            PostMessageW(hwnd, ACTION, action, 0);
            return 0;
        }
        WM_CLOSE | WM_HOTKEY | WM_TIMER
            if msg == WM_CLOSE
                || (msg == WM_HOTKEY && wp == HOTKEY as usize)
                || (msg == WM_TIMER && wp == DEADLINE) =>
        {
            EndMenu();
            PostQuitMessage(0);
            return 0;
        }
        WM_DISPLAYCHANGE | WM_DEVICECHANGE | WM_SETTINGCHANGE => REFRESH_MONITOR.set(true),
        // Layer windows receive this every time they cross a mixed-DPI seam.
        WM_DPICHANGED if hwnd == CONTROLLER.get() => REFRESH_MONITOR.set(true),
        _ if msg != 0 && msg == TASKBAR_CREATED.get() => REFRESH_TRAY.set(true),
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

unsafe fn register(module: HINSTANCE, name: PCWSTR) -> Result<(), String> {
    let class = WNDCLASSW {
        lpfnWndProc: Some(window_proc),
        hInstance: module,
        lpszClassName: name,
        ..zeroed()
    };
    if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
        return Err(error("注册窗口类失败"));
    }
    Ok(())
}

unsafe fn cursor() -> Option<POINT> {
    let mut p = POINT { x: 0, y: 0 };
    (GetCursorPos(&mut p) != 0).then_some(p)
}

struct Monitor {
    handle: HMONITOR,
    name: [u16; 32],
    rect: RECT,
}

unsafe extern "system" fn collect_monitor(
    handle: HMONITOR,
    _: HDC,
    _: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let mut info: MONITORINFOEXW = zeroed();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(handle, std::ptr::addr_of_mut!(info).cast()) != 0 {
        let r = info.monitorInfo.rcMonitor;
        if r.right > r.left && r.bottom > r.top {
            // EnumDisplayMonitors calls us synchronously on the owning thread.
            let monitors = &mut *(data as *mut Vec<Monitor>);
            monitors.push(Monitor {
                handle,
                name: info.szDevice,
                rect: r,
            });
        }
    }
    1
}

type Region = (f32, f32, f32, f32);

// Convert signed virtual-desktop coordinates to a common origin, preserving
// L-shaped layouts and asymmetric offsets. Mirrored displays share one region.
fn layout(mut screens: Vec<RECT>) -> (RECT, Vec<Region>) {
    let key = |r: &RECT| (r.left, r.top, r.right, r.bottom);
    screens.sort_unstable_by_key(key);
    screens.dedup_by_key(|r| key(r));
    let mut rect = screens[0];
    for r in &screens {
        rect.left = rect.left.min(r.left);
        rect.top = rect.top.min(r.top);
        rect.right = rect.right.max(r.right);
        rect.bottom = rect.bottom.max(r.bottom);
    }
    let regions = screens
        .iter()
        .map(|r| {
            (
                (r.left - rect.left) as f32,
                (r.top - rect.top) as f32,
                (r.right - rect.left) as f32,
                (r.bottom - rect.top) as f32,
            )
        })
        .collect();
    (rect, regions)
}

struct Display {
    home: [u16; 32],
    rect: RECT,
    regions: Vec<Region>,
    scale: f32,
}

impl Display {
    unsafe fn read(home: Option<[u16; 32]>, across: bool) -> Result<Self, String> {
        let mut screens: Vec<Monitor> = Vec::new();
        if EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(collect_monitor),
            (&mut screens as *mut Vec<Monitor>) as LPARAM,
        ) == 0
            || screens.is_empty()
        {
            return Err(error("读取显示器布局失败"));
        }
        // Keep the startup display by device name, not its temporary HMONITOR.
        // While disconnected, use the primary display and retain the original
        // preference for when the device is reconnected.
        let home = home.or_else(|| {
            let at = MonitorFromPoint(cursor()?, MONITOR_DEFAULTTONEAREST);
            screens.iter().find(|s| s.handle == at).map(|s| s.name)
        });
        let selected = screens
            .iter()
            .find(|s| Some(s.name) == home)
            .or_else(|| screens.iter().find(|s| s.rect.left == 0 && s.rect.top == 0))
            .unwrap_or(&screens[0]);
        // One scale across the entire scene prevents size jumps mid-stride.
        let (mut dx, mut dy) = (96, 96);
        if GetDpiForMonitor(selected.handle, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) < 0 || dx == 0 {
            dx = 96;
        }
        let (rect, regions) = if across {
            layout(screens.iter().map(|s| s.rect).collect())
        } else {
            layout(vec![selected.rect])
        };
        Ok(Self {
            home: home.unwrap_or(selected.name),
            rect,
            regions,
            scale: dx as f32 / 96.0,
        })
    }
}

/// One small, top-down, premultiplied BGRA buffer per transparent window.
struct Layer {
    hwnd: HWND,
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    pixels: *mut u32,
    side: i32,
    raise_on_present: bool,
}

impl Layer {
    unsafe fn new(module: HINSTANCE, class: PCWSTR, side: i32) -> Result<Self, String> {
        if !(1..=8192).contains(&side) {
            return Err(format!("无效的绘制尺寸 {side}"));
        }
        let mut layer = Self {
            hwnd: CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW,
                class,
                w!("桌面宠物"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                module,
                null(),
            ),
            dc: null_mut(),
            dib: null_mut(),
            old: null_mut(),
            pixels: null_mut(),
            side,
            raise_on_present: true,
        };
        if layer.hwnd.is_null() {
            return Err(error("创建透明窗口失败"));
        }
        layer.dc = CreateCompatibleDC(null_mut());
        if layer.dc.is_null() {
            return Err(error("创建画布失败"));
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side,
                biHeight: -side,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..zeroed()
            },
            ..zeroed()
        };
        let mut ptr = null_mut();
        layer.dib = CreateDIBSection(layer.dc, &info, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
        if layer.dib.is_null() || ptr.is_null() {
            return Err(error("分配画布像素失败"));
        }
        layer.old = SelectObject(layer.dc, layer.dib);
        if layer.old.is_null() {
            return Err(error("绑定画布失败"));
        }
        layer.pixels = ptr.cast();
        Ok(layer)
    }

    fn buffer(&mut self) -> &mut [u32] {
        // SAFETY: each 32bpp top-down DIB has a distinct allocation and no
        // row padding. The slice cannot outlive the exclusive Layer borrow.
        let n = self.side as usize;
        unsafe { std::slice::from_raw_parts_mut(self.pixels, n * n) }
    }

    unsafe fn present(&mut self, (x, y): (i32, i32), bounds: RECT) -> Result<(), String> {
        let n = self.side as usize;
        let dest = POINT {
            x: bounds.left + x,
            y: bounds.top + y,
        };
        // Clip only the selected desktop's outer bounds, never internal seams.
        let left = (-x).clamp(0, self.side) as usize;
        let right = (bounds.right - dest.x).clamp(0, self.side) as usize;
        let top = (-y).clamp(0, self.side) as usize;
        let bottom = (bounds.bottom - dest.y).clamp(0, self.side) as usize;
        let pixels = self.buffer();
        pixels[..top * n].fill(0);
        pixels[bottom * n..].fill(0);
        if left > 0 || right < n {
            for row in pixels.chunks_exact_mut(n) {
                row[..left].fill(0);
                row[right..].fill(0);
            }
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let size = SIZE {
            cx: self.side,
            cy: self.side,
        };
        let origin = POINT { x: 0, y: 0 };
        if UpdateLayeredWindow(
            self.hwnd,
            null_mut(),
            &dest,
            &size,
            self.dc,
            &origin,
            0,
            &blend,
            ULW_ALPHA,
        ) == 0
        {
            return Err(error("更新透明窗口失败"));
        }
        if self.raise_on_present {
            if SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            ) == 0
            {
                return Err(error("显示透明窗口失败"));
            }
            self.raise_on_present = false;
        }
        Ok(())
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            if !self.old.is_null() {
                SelectObject(self.dc, self.old);
            }
            if !self.dib.is_null() {
                DeleteObject(self.dib);
            }
            if !self.dc.is_null() {
                DeleteDC(self.dc);
            }
            if !self.hwnd.is_null() {
                DestroyWindow(self.hwnd);
            }
        }
    }
}

// Only disjoint pixel buffers are shared with workers. Their scoped tasks
// finish before any HWND or DC is used by the owning window thread.
struct Painter {
    pool: std::sync::OnceLock<Option<rayon::ThreadPool>>,
    origins: Vec<(i32, i32)>,
    web: Option<(Layer, u64)>,
}

impl Painter {
    fn new() -> Self {
        Self {
            pool: std::sync::OnceLock::new(),
            origins: Vec::new(),
            web: None,
        }
    }

    unsafe fn draw_web(
        &mut self,
        module: HINSTANCE,
        layers: &mut [Layer],
        scene: &Scene,
        bounds: RECT,
    ) -> Result<(), String> {
        let Some((side, revision)) = scene.web_layer() else {
            self.web = None;
            return Ok(());
        };
        if self
            .web
            .as_ref()
            .is_some_and(|(layer, _)| layer.side != side)
        {
            self.web = None;
        }
        let (layer, last) = match &mut self.web {
            Some(cached) => cached,
            None => {
                // The new web enters the topmost band first. Reassert the
                // pets' position above it once, without touching focus.
                for sprite in layers {
                    sprite.raise_on_present = true;
                }
                self.web.insert((Layer::new(module, WEB, side)?, revision))
            }
        };
        if layer.raise_on_present || *last != revision {
            let pos = scene.paint_web(layer.buffer());
            layer.present(pos, bounds)?;
            *last = revision;
        }
        Ok(())
    }

    unsafe fn draw(
        &mut self,
        layers: &mut [Layer],
        scene: &Scene,
        bounds: RECT,
    ) -> Result<(), String> {
        if layers.len() >= 6 {
            let pool = self.pool.get_or_init(|| {
                let n = std::thread::available_parallelism()
                    .map_or(1, usize::from)
                    .min(4);
                if n < 2 {
                    return None;
                }
                rayon::ThreadPoolBuilder::new().num_threads(n).build().ok()
            });
            if let Some(pool) = pool {
                let buffers: Vec<_> = layers.iter_mut().map(Layer::buffer).collect();
                let origins = &mut self.origins;
                pool.install(|| {
                    buffers
                        .into_par_iter()
                        .enumerate()
                        .map(|(i, buf)| scene.paint(i, buf))
                        .collect_into_vec(origins)
                });
                for (layer, &pos) in layers.iter_mut().zip(&self.origins) {
                    layer.present(pos, bounds)?;
                }
                return Ok(());
            }
        }
        for (i, layer) in layers.iter_mut().enumerate() {
            let pos = scene.paint(i, layer.buffer());
            layer.present(pos, bounds)?;
        }
        Ok(())
    }
}

struct Menu(HMENU);

impl Menu {
    unsafe fn new() -> Result<Self, String> {
        let h = CreatePopupMenu();
        if h.is_null() {
            return Err(error("创建托盘菜单失败"));
        }
        Ok(Self(h))
    }

    unsafe fn add(&self, id: usize, title: &str, flags: MENU_ITEM_FLAGS) -> Result<(), String> {
        let label: Vec<_> = title.encode_utf16().chain([0]).collect();
        if AppendMenuW(self.0, flags, id, label.as_ptr()) == 0 {
            return Err(error("添加托盘菜单项失败"));
        }
        Ok(())
    }

    unsafe fn submenu(&self, label: &str, child: Menu) -> Result<(), String> {
        self.add(child.0 as usize, label, MF_POPUP)?;
        std::mem::forget(child); // Windows destroys nested menus with their parent.
        Ok(())
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.0);
        }
    }
}

// Keep the notification area in sync with births and maturation without
// formatting text or messaging Explorer on every animation frame.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Population {
    kind: &'static str,
    bodies: usize,
    adults: usize,
    young: usize,
    stage: &'static str,
}

impl Population {
    fn read(scene: &Scene) -> Self {
        let adults = scene.adults().min(scene.count);
        let stage = match scene.stage() {
            "" if scene.breeding => "等待配对",
            "" => "自动繁殖已关闭",
            stage => stage,
        };
        Self {
            kind: scene.species_name(),
            bodies: scene.remains_count(),
            adults,
            young: scene.count - adults,
            stage,
        }
    }

    fn summary(self) -> String {
        let dead = if self.bodies > 0 {
            format!(" · 残骸 {}", self.bodies)
        } else {
            String::new()
        };
        format!(
            "{} · 成体 {} · 幼体 {}{} · {}",
            self.kind, self.adults, self.young, dead, self.stage
        )
    }
}

struct Controller {
    hwnd: HWND,
    icon: NOTIFYICONDATAW,
    hotkey: bool,
    population: Population,
}

impl Controller {
    unsafe fn new(module: HINSTANCE, scene: &Scene, test: Option<f32>) -> Result<Self, String> {
        let name = if test.is_some() {
            TEST_CONTROL
        } else {
            CONTROL
        };
        register(module, name)?;
        TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            name,
            w!("桌面宠物"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            module,
            null(),
        );
        if hwnd.is_null() {
            return Err(error("创建控制窗口失败"));
        }
        CONTROLLER.set(hwnd);
        let mut hicon = LoadIconW(module, 1usize as PCWSTR);
        if hicon.is_null() {
            hicon = LoadIconW(null_mut(), IDI_APPLICATION);
        }
        let mut controller = Self {
            hwnd,
            population: Population::read(scene),
            hotkey: RegisterHotKey(
                hwnd,
                HOTKEY,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                VK_Q as u32,
            ) != 0,
            icon: NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: 1,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                uCallbackMessage: TRAY,
                hIcon: hicon,
                ..zeroed()
            },
        };
        if let Some(seconds) = test {
            let ms = ((seconds * 1000.0) as u32).max(1);
            if SetTimer(hwnd, DEADLINE, ms, None) == 0 {
                return Err(error("设置测试计时器失败"));
            }
        }
        controller.update_tray(scene)?;
        Ok(controller)
    }

    unsafe fn update_tray(&mut self, scene: &Scene) -> Result<(), String> {
        self.population = Population::read(scene);
        let state = if scene.paused {
            "已暂停"
        } else {
            "活动中"
        };
        let toggle = if scene.paused { "继续" } else { "暂停" };
        let quit = if self.hotkey {
            "Ctrl+Alt+Q 退出"
        } else {
            "快捷键已占用，再次启动可退出"
        };
        let label = format!(
            "桌面宠物 · {} 只 · {state}\n{}\n左键{toggle}，右键菜单\n{quit}",
            scene.count,
            self.population.summary()
        );
        self.icon.szTip.fill(0);
        for (slot, ch) in self
            .icon
            .szTip
            .iter_mut()
            .take(127)
            .zip(label.encode_utf16())
        {
            *slot = ch;
        }
        if Shell_NotifyIconW(NIM_MODIFY, &self.icon) == 0
            && Shell_NotifyIconW(NIM_ADD, &self.icon) == 0
            && !self.hotkey
        {
            return Err("无法创建托盘图标，且 Ctrl+Alt+Q 已被占用。".into());
        }
        Ok(())
    }

    unsafe fn popup(&self, scene: &Scene, across: bool) -> Result<usize, String> {
        let Some(p) = cursor() else { return Ok(0) };
        let menu = Menu::new()?;
        let checked = |yes| if yes { MF_CHECKED } else { MF_STRING };
        let population = Population::read(scene);
        menu.add(0, &population.summary(), MF_GRAYED)?;
        menu.add(0, "", MF_SEPARATOR)?;
        let toggle = if scene.paused {
            "继续活动(&P)"
        } else {
            "暂停并隐藏(&P)"
        };
        menu.add(PAUSE, toggle, MF_STRING)?;
        let kinds = Menu::new()?;
        for (i, k) in Species::ALL.iter().enumerate() {
            kinds.add(KIND + i, k.label(), checked(scene.selection() == Some(*k)))?;
        }
        kinds.add(0, "", MF_SEPARATOR)?;
        kinds.add(MIX, "四种混养", checked(scene.selection().is_none()))?;
        menu.submenu(&format!("切换宠物 · {}(&T)", scene.species_name()), kinds)?;
        let extra = Menu::new()?;
        for (i, kind) in Species::ALL.iter().enumerate() {
            let title = format!("{}    已有 {} 只", kind.label(), scene.population_of(*kind));
            extra.add(
                ADD + i,
                &title,
                if scene.can_add() {
                    MF_STRING
                } else {
                    MF_GRAYED
                },
            )?;
        }
        menu.submenu("添加一只(&A)", extra)?;
        menu.add(SCATTER, "炸窝(&S)", MF_STRING)?;
        menu.add(FLEE, "躲避鼠标(&M)", checked(scene.flee))?;
        menu.add(ACROSS_SCREENS, "跨屏活动(&D)", checked(across))?;
        menu.add(0, "", MF_SEPARATOR)?;
        menu.add(BREEDING, "自动繁殖(&B)", checked(scene.breeding))?;
        menu.add(
            PAIR_NOW,
            "立即配对(&R)",
            if scene.can_pair() {
                MF_STRING
            } else {
                MF_GRAYED
            },
        )?;
        let limit = Menu::new()?;
        for n in LIMITS {
            limit.add(
                LIMIT_BASE + n,
                &format!("{n} 只"),
                checked(n == scene.limit),
            )?;
        }
        menu.submenu(&format!("繁殖上限 · {} 只(&L)", scene.limit), limit)?;
        if scene.selection().is_none() || scene.selection() == Some(Species::Roach) {
            let life = Menu::new()?;
            life.add(AGING, "自然死亡", checked(scene.aging))?;
            life.add(FEEDING, "同类取食", checked(scene.scavenging))?;
            life.add(0, "", MF_SEPARATOR)?;
            life.add(
                EXPIRE_ONE,
                "模拟一只死亡",
                if scene.can_expire() {
                    MF_STRING
                } else {
                    MF_GRAYED
                },
            )?;
            life.add(
                CLEAR_REMAINS,
                "清理残骸",
                if population.bodies > 0 {
                    MF_STRING
                } else {
                    MF_GRAYED
                },
            )?;
            menu.submenu("蟑螂生命周期", life)?;
        }
        if matches!(scene.selection(), None | Some(Species::Spider)) {
            let web = Menu::new()?;
            web.add(AUTO_WEB, "自动织网", checked(scene.auto_web()))?;
            web.add(
                WEAVE_NOW,
                "立即织网",
                if scene.can_weave() {
                    MF_STRING
                } else {
                    MF_GRAYED
                },
            )?;
            web.add(
                CLEAR_WEB,
                "清除蛛网",
                if scene.web_layer().is_some() || scene.weaving() {
                    MF_STRING
                } else {
                    MF_GRAYED
                },
            )?;
            web.add(0, "", MF_SEPARATOR)?;
            web.add(PREDATION, "捕食苍蝇", checked(scene.predation()))?;
            web.add(
                RELEASE_FLY,
                "放飞一只苍蝇",
                if scene.can_release_fly() {
                    MF_STRING
                } else {
                    MF_GRAYED
                },
            )?;
            menu.submenu("蜘蛛织网", web)?;
        }
        menu.add(0, "", MF_SEPARATOR)?;
        let count = Menu::new()?;
        for n in [1, 2, 3, 6, 12] {
            count.add(
                COUNT + n,
                &format!("{n} 只成体"),
                checked(n == scene.count && population.young == 0),
            )?;
        }
        menu.submenu("重设数量(&N)", count)?;
        let size = Menu::new()?;
        for (i, label) in ["小号 · 70%", "标准 · 100%", "巨型 · 150%"]
            .iter()
            .enumerate()
        {
            size.add(
                SIZE_BASE + i,
                label,
                checked((scene.scale - SCALES[i]).abs() < 0.001),
            )?;
        }
        menu.submenu("大小(&Z)", size)?;
        menu.add(0, "", MF_SEPARATOR)?;
        let quit = if self.hotkey {
            "退出(&Q)\tCtrl+Alt+Q"
        } else {
            "退出(&Q)"
        };
        menu.add(EXIT, quit, MF_STRING)?;
        SetForegroundWindow(self.hwnd);
        let id = TrackPopupMenu(
            menu.0,
            TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY | TPM_WORKAREA,
            p.x,
            p.y,
            0,
            self.hwnd,
            null(),
        );
        PostMessageW(self.hwnd, WM_NULL, 0, 0);
        Ok(id as usize)
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        unsafe {
            if self.hotkey {
                UnregisterHotKey(self.hwnd, HOTKEY);
            }
            Shell_NotifyIconW(NIM_DELETE, &self.icon);
            CONTROLLER.set(null_mut());
            DestroyWindow(self.hwnd);
        }
    }
}

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

/// A one-shot timer avoids a system-wide timer-resolution change. The pause
/// path blocks indefinitely until a shell message or the second launch arrives.
unsafe fn wait(stop: HANDLE, timer: HANDLE, delay: Option<Duration>) -> Result<bool, String> {
    let handles = [stop, timer];
    let (count, timeout) = if let Some(delay) = delay {
        let due = -((delay.as_nanos() / 100).max(1) as i64);
        if !timer.is_null() && SetWaitableTimer(timer, &due, 0, None, null(), 0) != 0 {
            (2, INFINITE)
        } else {
            (1, delay.as_millis().max(1) as u32)
        }
    } else {
        (1, INFINITE)
    };
    match MsgWaitForMultipleObjectsEx(
        count,
        handles.as_ptr(),
        timeout,
        QS_ALLINPUT,
        MWMO_INPUTAVAILABLE,
    ) {
        WAIT_FAILED => Err(error("等待窗口消息失败")),
        WAIT_OBJECT_0 => Ok(false),
        _ => Ok(true),
    }
}

pub fn run(scene: Scene, test_seconds: Option<f32>) -> Result<(), String> {
    unsafe { event_loop(scene, test_seconds) }
}

unsafe fn event_loop(mut scene: Scene, test_seconds: Option<f32>) -> Result<(), String> {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let event_name = if test_seconds.is_none() { STOP } else { null() };
    SetLastError(ERROR_SUCCESS);
    let stop = Handle(CreateEventW(null(), 1, 0, event_name));
    if stop.0.is_null() {
        return Err(error("创建退出信号失败"));
    }
    if test_seconds.is_none() && GetLastError() == ERROR_ALREADY_EXISTS {
        if SetEvent(stop.0) == 0 {
            return Err(error("发送退出信号失败"));
        }
        // Wake the modal popup loop too, if the menu happens to be open.
        let previous = FindWindowW(CONTROL, null());
        if !previous.is_null() {
            PostMessageW(previous, WM_CLOSE, 0, 0);
        }
        return Ok(());
    }
    let module = GetModuleHandleW(null());
    register(module, SPRITE)?;
    register(module, WEB)?;
    let mut across = true;
    let mut display = Display::read(None, across)?;
    let mut retry_layout = None;
    if cfg!(feature = "insect-preview") {
        // A pair only a few pixels long is hard to find on a large desktop.
        // Limit the spawn area, then immediately restore all real boundaries.
        let r = display.rect;
        if let Some(pt) = cursor() {
            let (x, y) = ((pt.x - r.left) as f32, (pt.y - r.top) as f32);
            if let Some(&(l, t, right, bottom)) = display
                .regions
                .iter()
                .find(|&&(l, t, right, bottom)| x >= l && x < right && y >= t && y < bottom)
            {
                let range = 130. * display.scale;
                scene.set_displays(&[(
                    (x - range).max(l),
                    (y - range).max(t),
                    (x + range).min(right),
                    (y + range).min(bottom),
                )]);
            }
        }
        scene.select(Some(Species::Ant));
        scene.set_count(1);
        scene.tick(
            0.,
            (r.right - r.left) as f32,
            (r.bottom - r.top) as f32,
            display.scale,
            None,
        );
        scene.add_one(Species::Fly);
    }
    scene.set_displays(&display.regions);
    if cfg!(feature = "hunt-preview") {
        // Skip the empty desktop and the first 20 seconds of construction.
        // Start with the regular mixed colony, one web and a fly passing by.
        let r = display.rect;
        scene.select(None);
        scene.weave_now();
        for _ in 0..60 * 36 {
            scene.tick(
                1. / 60.,
                (r.right - r.left) as f32,
                (r.bottom - r.top) as f32,
                display.scale,
                None,
            );
            if scene.can_release_fly() {
                break;
            }
        }
    }
    let mut release_at =
        cfg!(feature = "hunt-preview").then(|| Instant::now() + Duration::from_millis(1100));
    let mut controller = Controller::new(module, &scene, test_seconds)?;
    let mut layers: Vec<Layer> = Vec::new();
    let mut painter = Painter::new();
    let timer = Handle(CreateWaitableTimerExW(
        null(),
        null(),
        CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
        TIMER_ALL_ACCESS,
    ));
    let period = Duration::from_nanos(1_000_000_000 / 60);
    let mut next = Instant::now();
    let mut last = next - period;
    loop {
        let mut msg: MSG = zeroed();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                return Ok(());
            }
            if msg.hwnd == controller.hwnd && msg.message == ACTION {
                let id = match msg.wParam {
                    POPUP => controller.popup(&scene, across)?,
                    id => id,
                };
                match id {
                    EXIT => return Ok(()),
                    PAUSE => scene.paused = !scene.paused,
                    FLEE => scene.flee = !scene.flee,
                    SCATTER => {
                        scene.paused = false;
                        scene.scatter();
                    }
                    BREEDING => scene.set_breeding(!scene.breeding),
                    AGING => scene.aging = !scene.aging,
                    FEEDING => scene.scavenging = !scene.scavenging,
                    EXPIRE_ONE if scene.can_expire() => {
                        scene.paused = false;
                        scene.expire_one();
                    }
                    CLEAR_REMAINS => scene.clear_remains(),
                    AUTO_WEB => scene.set_auto_web(!scene.auto_web()),
                    WEAVE_NOW if scene.can_weave() => {
                        scene.paused = false;
                        scene.weave_now();
                    }
                    CLEAR_WEB => scene.clear_web(),
                    PREDATION => scene.set_predation(!scene.predation()),
                    RELEASE_FLY if scene.can_release_fly() => scene.release_fly(),
                    id if (KIND..=MIX).contains(&id) => {
                        scene.select(Species::ALL.get(id - KIND).copied());
                        scene.paused = false;
                    }
                    id if (ADD..ADD + Species::ALL.len()).contains(&id) && scene.can_add() => {
                        scene.add_one(Species::ALL[id - ADD]);
                        scene.paused = false;
                    }
                    ACROSS_SCREENS => {
                        across = !across;
                        REFRESH_MONITOR.set(true);
                    }
                    PAIR_NOW if scene.can_pair() => {
                        scene.paused = false;
                        scene.pair_now();
                    }
                    id if (COUNT + 1..=COUNT + 12).contains(&id) => scene.set_count(id - COUNT),
                    id if (SIZE_BASE..SIZE_BASE + SCALES.len()).contains(&id) => {
                        scene.scale = SCALES[id - SIZE_BASE]
                    }
                    id if id >= LIMIT_BASE && LIMITS.contains(&(id - LIMIT_BASE)) => {
                        scene.set_limit(id - LIMIT_BASE);
                    }
                    _ => continue,
                }
                if scene.paused {
                    layers.clear();
                    painter.web = None;
                }
                REFRESH_TRAY.set(true);
                next = Instant::now();
                last = next - period;
            } else {
                DispatchMessageW(&msg);
            }
        }
        if REFRESH_MONITOR.replace(false)
            || retry_layout.is_some_and(|deadline| Instant::now() >= deadline)
        {
            match Display::read(Some(display.home), across) {
                Ok(updated) => {
                    // Even an unchanged web may have a new desktop origin.
                    if display.regions != updated.regions
                        || display.rect.left != updated.rect.left
                        || display.rect.top != updated.rect.top
                        || display.scale != updated.scale
                    {
                        painter.web = None;
                    }
                    if display.regions != updated.regions {
                        scene.set_displays(&updated.regions);
                    }
                    display = updated;
                    retry_layout = None;
                }
                // Hot-plug can briefly leave no monitor during reconfiguration.
                Err(_) => retry_layout = Some(Instant::now() + Duration::from_millis(500)),
            }
        }
        let now = Instant::now();
        if !scene.paused && now >= next {
            let dt = now.duration_since(last).as_secs_f32().min(0.05);
            last = now;
            next += period;
            if next <= now {
                next = now + period;
            }
            let r = display.rect;
            let mouse = cursor().map(|p| ((p.x - r.left) as f32, (p.y - r.top) as f32));
            if release_at.is_some_and(|when| now >= when) {
                release_at = None;
                scene.release_fly();
            }
            scene.tick(
                dt,
                (r.right - r.left) as f32,
                (r.bottom - r.top) as f32,
                display.scale,
                mouse,
            );
            // Egg cases use their own layers and do not count as animals.
            // The tick can replace a case with several nymphs in a single frame.
            let total = scene.layers();
            layers.truncate(total);
            for i in 0..total {
                let side = scene.size(i);
                if i == layers.len() {
                    layers.push(Layer::new(module, SPRITE, side)?);
                } else if layers[i].side != side {
                    layers[i] = Layer::new(module, SPRITE, side)?;
                }
            }
            painter.draw_web(module, &mut layers, &scene, r)?;
            painter.draw(&mut layers, &scene, r)?;
        }
        if REFRESH_TRAY.replace(false) || controller.population != Population::read(&scene) {
            controller.update_tray(&scene)?;
        }
        let delay = (!scene.paused).then(|| next.saturating_duration_since(Instant::now()));
        if !wait(stop.0, timer.0, delay)? {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_origins_and_mirrors_keep_one_region_per_surface() {
        let primary = RECT {
            left: 0,
            top: 0,
            right: 2560,
            bottom: 1440,
        };
        let left = RECT {
            left: -1080,
            top: -320,
            right: 0,
            bottom: 1600,
        };
        let (r, regions) = layout(vec![primary, left, primary]);
        assert_eq!(
            (r.left, r.top, r.right, r.bottom),
            (-1080, -320, 2560, 1600)
        );
        assert_eq!(
            regions,
            [(0.0, 0.0, 1080.0, 1920.0), (1080.0, 320.0, 3640.0, 1760.0)]
        );
        assert_eq!(regions, layout(vec![left, primary]).1);
        assert_eq!(layout(vec![left]).1, [(0.0, 0.0, 1080.0, 1920.0)]);
    }
}
