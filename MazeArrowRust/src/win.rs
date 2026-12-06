//! Petites fonctions Windows : instance unique, thème du système, sons.

use std::ffi::c_void;

#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowW(class: *const u16, title: *const u16) -> isize;
    fn IsIconic(hwnd: isize) -> i32;
    fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
    fn SetForegroundWindow(hwnd: isize) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateMutexW(attributes: *const c_void, initial_owner: i32, name: *const u16) -> isize;
    fn GetLastError() -> u32;
    fn GetUserDefaultUILanguage() -> u16;
    fn GetLocalTime(time: *mut [u16; 8]);
}

#[link(name = "winmm")]
unsafe extern "system" {
    fn PlaySoundW(sound: *const u8, module: isize, flags: u32) -> i32;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(
        key: isize,
        subkey: *const u16,
        value: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut c_void,
        len: *mut u32,
    ) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Renvoie true si cette instance est la première. Sinon, réactive la fenêtre existante
/// (retrouvée par son titre) et renvoie false.
pub fn single_instance(title: &str) -> bool {
    const ERROR_ALREADY_EXISTS: u32 = 183;
    const SW_RESTORE: i32 = 9;
    unsafe {
        // Le mutex reste ouvert jusqu'à la fin du processus.
        let mutex = CreateMutexW(std::ptr::null(), 1, wide("MazeArrowRust.SingleInstance.3b9d").as_ptr());
        if mutex != 0 && GetLastError() != ERROR_ALREADY_EXISTS {
            return true;
        }
        let hwnd = FindWindowW(std::ptr::null(), wide(title).as_ptr());
        if hwnd != 0 {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd);
        }
        false
    }
}

/// Rectangle couvrant tous les écrans : (gauche, haut, largeur, hauteur).
pub fn virtual_screen() -> (f64, f64, f64, f64) {
    unsafe {
        (
            GetSystemMetrics(76) as f64,
            GetSystemMetrics(77) as f64,
            GetSystemMetrics(78) as f64,
            GetSystemMetrics(79) as f64,
        )
    }
}

/// Date du jour, à l'heure locale : année, mois, jour.
pub fn today() -> (i32, u32, u32) {
    // SYSTEMTIME : année, mois, jour de la semaine, jour, heure, minute, seconde, millisecondes.
    let mut time = [0u16; 8];
    unsafe { GetLocalTime(&mut time) };
    (time[0] as i32, time[1] as u32, time[3] as u32)
}

/// Vrai si la langue d'affichage de Windows, pour cet utilisateur, est le français.
pub fn system_is_french() -> bool {
    const LANG_FRENCH: u16 = 0x0C;
    unsafe { GetUserDefaultUILanguage() & 0x3FF == LANG_FRENCH }
}

/// Vrai si Windows est réglé sur le mode sombre pour les applications.
pub fn system_prefers_dark() -> bool {
    const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as i32 as isize;
    const RRF_RT_REG_DWORD: u32 = 0x10;
    let mut value: u32 = 1;
    let mut len: u32 = 4;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),
            wide("AppsUseLightTheme").as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut value as *mut u32).cast(),
            &mut len,
        )
    };
    status == 0 && value == 0
}

/// Joue un fichier WAV en mémoire, sans attendre la fin. Le tampon doit vivre aussi longtemps
/// que la lecture, d'où l'exigence `'static`.
pub fn play_wav(wav: &'static [u8]) {
    const SND_ASYNC: u32 = 0x1;
    const SND_NODEFAULT: u32 = 0x2;
    const SND_MEMORY: u32 = 0x4;
    unsafe {
        PlaySoundW(wav.as_ptr(), 0, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
    }
}
