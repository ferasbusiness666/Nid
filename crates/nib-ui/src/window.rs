//! Main window: class registration, message loop, DPI handling, painting.
//!
//! Phase 0 scope — create the window, keep `nib_render::Renderer` fed with
//! size/DPI changes, and paint on `WM_PAINT`. Input handling (and with it the
//! Section 4.1 selection model) arrives in Phase 1.

use nib_render::Renderer;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, PAINTSTRUCT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
    SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DispatchMessageW,
    GWLP_USERDATA, GetClientRect, GetMessageW, GetWindowLongPtrW, HICON, IDC_ARROW,
    IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTSIZE, LR_SHARED, LoadCursorW, LoadIconW, LoadImageW,
    MB_ICONERROR, MB_OK, MSG, MessageBoxW, PostQuitMessage, RegisterClassExW, SIZE_MINIMIZED,
    SW_SHOW, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TranslateMessage, WINDOW_EX_STYLE, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_PAINT,
    WM_SIZE, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
};
use windows::core::{Error, HSTRING, Result, w};

/// Per-window state, owned by the window via `GWLP_USERDATA`.
/// Allocated after `CreateWindowExW`, freed in `WM_DESTROY`.
struct WindowState {
    renderer: Renderer,
}

/// Create the main window and run the message loop until the window closes.
pub fn run() -> Result<()> {
    let result = run_inner();
    if let Err(e) = &result {
        // Release builds use the windows subsystem (no console), so a fatal
        // startup error must be surfaced visibly, not just on stderr.
        let text = HSTRING::from(format!("Nib could not start:\n\n{e}"));
        unsafe { MessageBoxW(None, &text, w!("Nib"), MB_OK | MB_ICONERROR) };
    }
    result
}

fn run_inner() -> Result<()> {
    unsafe {
        // Per-monitor-V2 DPI awareness, set as early as possible. May fail if
        // already set (e.g. via a future manifest) — that is fine.
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let hinstance = GetModuleHandleW(None)?;
        let class_name = w!("Nib.MainWindow");
        let icon = load_app_icon(hinstance.into());

        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: hinstance.into(),
            hIcon: icon,
            hIconSm: icon,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: class_name,
            // No background brush: WM_PAINT covers the whole client area, and
            // letting Windows pre-fill it would only add flicker.
            ..Default::default()
        };
        if RegisterClassExW(&wc) == 0 {
            return Err(Error::from_thread());
        }

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class_name,
            w!("Nib"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            None,
            None,
            Some(hinstance.into()),
            None,
        )?;

        let dpi = GetDpiForWindow(hwnd);
        let mut client = RECT::default();
        GetClientRect(hwnd, &mut client)?;
        let renderer = Renderer::new(
            hwnd,
            dpi as f32,
            (client.right - client.left) as u32,
            (client.bottom - client.top) as u32,
        )?;

        let state = Box::new(WindowState { renderer });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);

        let _ = ShowWindow(hwnd, SW_SHOW);

        let mut msg = MSG::default();
        loop {
            let ret = GetMessageW(&mut msg, None, 0, 0);
            match ret.0 {
                -1 => return Err(Error::from_thread()),
                0 => return Ok(()), // WM_QUIT
                _ => {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
    }
}

/// The embedded icon resource id — must match `set_icon_with_id` in
/// `app/build.rs`. Falls back to the stock application icon so a build
/// without embedded resources (e.g. cross-compiled without a resource
/// compiler) still comes up.
fn load_app_icon(hinstance: windows::Win32::Foundation::HINSTANCE) -> HICON {
    unsafe {
        LoadImageW(
            Some(hinstance),
            w!("nib_app_icon"),
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        )
        .map(|handle| HICON(handle.0))
        .or_else(|_| LoadIconW(None, IDI_APPLICATION))
        .unwrap_or_default()
    }
}

fn state_from(hwnd: HWND) -> Option<&'static mut WindowState> {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
        ptr.as_mut()
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            if let Some(state) = state_from(hwnd) {
                unsafe {
                    let mut ps = PAINTSTRUCT::default();
                    let _hdc = BeginPaint(hwnd, &mut ps);
                    if let Err(e) = state.renderer.render() {
                        // Unrecoverable render errors shouldn't kill the
                        // message loop; log and keep the window responsive.
                        eprintln!("nib: render error: {e}");
                    }
                    let _ = EndPaint(hwnd, &ps);
                }
                return LRESULT(0);
            }
        }
        WM_SIZE => {
            if let Some(state) = state_from(hwnd) {
                if wparam.0 as u32 != SIZE_MINIMIZED {
                    let width = (lparam.0 as u32) & 0xFFFF;
                    let height = ((lparam.0 as u32) >> 16) & 0xFFFF;
                    state.renderer.resize(width, height);
                }
                return LRESULT(0);
            }
        }
        WM_DPICHANGED => {
            if let Some(state) = state_from(hwnd) {
                let new_dpi = (wparam.0 & 0xFFFF) as f32;
                state.renderer.set_dpi(new_dpi);
                // lparam points at the window rect Windows suggests for the
                // new monitor; adopting it keeps the physical size stable.
                let suggested = unsafe { &*(lparam.0 as *const RECT) };
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        suggested.left,
                        suggested.top,
                        suggested.right - suggested.left,
                        suggested.bottom - suggested.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                return LRESULT(0);
            }
        }
        WM_ERASEBKGND => {
            // WM_PAINT repaints everything; skipping the erase avoids flicker.
            return LRESULT(1);
        }
        WM_DESTROY => {
            unsafe {
                let ptr = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *mut WindowState;
                if !ptr.is_null() {
                    drop(Box::from_raw(ptr));
                }
                PostQuitMessage(0);
            }
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
