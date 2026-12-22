use std::ffi::c_void;
use std::ptr::null_mut;

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::Win32::UI::Accessibility::{CUIAutomation8, IUIAutomation2, IUIAutomationElement};
use windows_core::{BOOL, GUID, HRESULT, IUnknown, PWSTR, Result, interface};

use crate::window::{self, Window};

const APPLICATION_RESOLVER: GUID = GUID::from_u128(0x660b90c8_73a9_4b58_8cae_355b7f55341b);
const BUTTON_ID_PREFIX: &str = "Appid: ";
const BUTTON_DEPTH: usize = 4;
const TIMEOUT_MS: u32 = 1_500;

#[interface("de25675a-72de-44b4-9373-05170450c140")]
unsafe trait IApplicationResolver: IUnknown {
    fn id_of_shortcut(&self, item: *mut c_void, id: *mut PWSTR) -> HRESULT;
    fn id_of_shortcut_object(
        &self,
        link: *mut c_void,
        item: *mut c_void,
        id: *mut PWSTR,
    ) -> HRESULT;
    fn id_of_window(
        &self,
        window: HWND,
        id: *mut PWSTR,
        is_pinning_prevented: *mut BOOL,
        is_explicit: *mut BOOL,
        is_pinned_by_id: *mut BOOL,
    ) -> HRESULT;
}

struct Applications(IApplicationResolver);

impl Applications {
    fn new() -> Result<Self> {
        start_com();
        unsafe { CoCreateInstance(&APPLICATION_RESOLVER, None, CLSCTX_INPROC_SERVER) }.map(Self)
    }

    fn of_window(&self, window: Window) -> Option<String> {
        let mut id = PWSTR(null_mut());
        let mut flags = [BOOL::default(); 3];
        let [first, second, third] = &mut flags;
        unsafe {
            self.0
                .id_of_window(HWND(window.raw()), &raw mut id, first, second, third)
                .ok()
                .ok()?;
            let text = (!id.is_null()).then(|| id.to_string().ok()).flatten();
            CoTaskMemFree(Some(id.0.cast()));
            text
        }
    }
}

pub fn application_at(x: i32, y: i32) -> Option<String> {
    start_com();
    find_button(POINT { x, y }).ok().flatten()
}

pub fn processes_of(application: &str) -> Vec<u32> {
    let Ok(applications) = Applications::new() else {
        return Vec::new();
    };
    let (visible, hidden): (Vec<Window>, Vec<Window>) = window::all()
        .into_iter()
        .filter(|window| applications.of_window(*window).as_deref() == Some(application))
        .partition(|window| window.is_visible());
    let found = owners(&visible);
    if found.is_empty() {
        return owners(&hidden);
    }
    found
}

fn owners(windows: &[Window]) -> Vec<u32> {
    let mut owners: Vec<u32> = windows.iter().filter_map(|window| window.owner()).collect();
    owners.sort_unstable();
    owners.dedup();
    owners
}

fn find_button(point: POINT) -> Result<Option<String>> {
    unsafe {
        let automation: IUIAutomation2 =
            CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
        automation.SetConnectionTimeout(TIMEOUT_MS)?;
        automation.SetTransactionTimeout(TIMEOUT_MS)?;
        let walker = automation.ControlViewWalker()?;
        let mut element: IUIAutomationElement = automation.ElementFromPoint(point)?;
        for _ in 0..BUTTON_DEPTH {
            let id = String::from_utf16_lossy(&element.CurrentAutomationId()?);
            if let Some(application) = id.strip_prefix(BUTTON_ID_PREFIX) {
                return Ok(Some(application.to_owned()));
            }
            element = walker.GetParentElement(&element)?;
        }
    }
    Ok(None)
}

fn start_com() {
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}
