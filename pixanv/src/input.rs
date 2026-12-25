use pastey::paste;
use smol_str::SmolStr;
use winit::keyboard::KeyCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InputAxis {
    MouseX,
    MouseY,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorMode {
    Normal,
    Hidden,
    Sticky,
}

macro_rules! extended_input_enum {
    (
        keys { $($key:ident),* $(,)? }
        other { $($other:ident),* $(,)? }
    ) => {
        paste!{
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
            #[non_exhaustive]
            #[repr(usize)]
            pub enum InputButton {
                $([<Kb $key>],)*
                $($other,)*
            }

            impl InputButton {
                const ALL_BUTTONS: &'static [Self] = &[
                    $(Self::[<Kb $key>],)*
                    $(Self::$other,)*
                ];

                pub(crate) const BUTTON_COUNT: usize = Self::ALL_BUTTONS.len();

                #[inline]
                pub(crate) const fn index(self) -> usize {
                    self as usize
                }

                 #[inline]
                pub const fn from_code(code: usize) -> Option<Self> {
                    if code < Self::BUTTON_COUNT {
                        Some(Self::ALL_BUTTONS[code])
                    } else {
                        None
                    }
                }
            }

            impl TryFrom<KeyCode> for InputButton {
                type Error = KeyCode;

                #[inline]
                fn try_from(code: KeyCode) -> Result<Self, Self::Error> {
                    match code {
                        $(KeyCode::$key => Ok(Self::[<Kb $key>]),)*
                        _ => Err(code),
                    }
                }
            }
        }
    };
}

extended_input_enum! {
    keys {
        Backquote, Backslash, BracketLeft, BracketRight, Comma,
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5,
        Digit6, Digit7, Digit8, Digit9,
        Equal, IntlBackslash, IntlRo, IntlYen,
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI,
        KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR,
        KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
        Minus, Period, Quote, Semicolon, Slash,
        AltLeft, AltRight, Backspace, CapsLock, ContextMenu, ControlLeft, ControlRight,
        Enter, ShiftLeft, ShiftRight, Space, Tab,
        Convert, KanaMode, Lang1, Lang2, Lang3, Lang4, Lang5, NonConvert,
        Delete, End, Help, Home, Insert, PageDown, PageUp,
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp,
        NumLock, Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5,
        Numpad6, Numpad7, Numpad8, Numpad9, NumpadAdd, NumpadBackspace, NumpadClear,
        NumpadClearEntry, NumpadComma, NumpadDecimal, NumpadDivide, NumpadEnter,
        NumpadEqual, NumpadHash, NumpadMemoryAdd, NumpadMemoryClear, NumpadMemoryRecall,
        NumpadMemoryStore, NumpadMemorySubtract, NumpadMultiply, NumpadParenLeft,
        NumpadParenRight, NumpadStar, NumpadSubtract,
        Escape, Fn, FnLock, PrintScreen, ScrollLock, Pause,
        BrowserBack, BrowserFavorites, BrowserForward, BrowserHome, BrowserRefresh, BrowserSearch, BrowserStop,
        Eject, LaunchApp1, LaunchApp2, LaunchMail,
        MediaPlayPause, MediaSelect, MediaStop, MediaTrackNext, MediaTrackPrevious,
        Power, Sleep, AudioVolumeDown, AudioVolumeMute, AudioVolumeUp, WakeUp,
        Hyper, Turbo, Abort, Resume, Suspend, Again, Copy, Cut, Find,
        Open, Paste, Props, Select, Undo, Hiragana, Katakana,
        F1,  F2,  F3,  F4,  F5,  F6,  F7,
        F8,  F9,  F10, F11, F12, F13, F14,
        F15, F16, F17, F18, F19, F20, F21,
        F22, F23, F24, F25, F26, F27, F28,
        F29, F30, F31, F32, F33, F34, F35,
    }

    other {
        MouseLeft,
        MouseRight,
        MouseMiddle,
        MouseBack,
        MouseForward,
        WheelUp,
        WheelDown,
        WheelLeft,
        WheelRight,
    }
}

impl From<InputButton> for SmolStr {
    fn from(value: InputButton) -> Self {
        match value {
            InputButton::KbBackquote => SmolStr::new("~"),
            InputButton::KbBackslash => SmolStr::new("\\"),
            InputButton::KbBracketLeft => SmolStr::new("["),
            InputButton::KbBracketRight => SmolStr::new("]"),
            InputButton::KbComma => SmolStr::new(","),
            InputButton::KbDigit0 => SmolStr::new("0"),
            InputButton::KbDigit1 => SmolStr::new("1"),
            InputButton::KbDigit2 => SmolStr::new("2"),
            InputButton::KbDigit3 => SmolStr::new("3"),
            InputButton::KbDigit4 => SmolStr::new("4"),
            InputButton::KbDigit5 => SmolStr::new("5"),
            InputButton::KbDigit6 => SmolStr::new("6"),
            InputButton::KbDigit7 => SmolStr::new("7"),
            InputButton::KbDigit8 => SmolStr::new("8"),
            InputButton::KbDigit9 => SmolStr::new("9"),
            InputButton::KbEqual => SmolStr::new("="),
            InputButton::KbIntlBackslash => SmolStr::new("\\"),
            InputButton::KbIntlRo => SmolStr::new("Ro"),
            InputButton::KbIntlYen => SmolStr::new("Yen"),
            InputButton::KbKeyA => SmolStr::new("A"),
            InputButton::KbKeyB => SmolStr::new("B"),
            InputButton::KbKeyC => SmolStr::new("C"),
            InputButton::KbKeyD => SmolStr::new("D"),
            InputButton::KbKeyE => SmolStr::new("E"),
            InputButton::KbKeyF => SmolStr::new("F"),
            InputButton::KbKeyG => SmolStr::new("G"),
            InputButton::KbKeyH => SmolStr::new("H"),
            InputButton::KbKeyI => SmolStr::new("I"),
            InputButton::KbKeyJ => SmolStr::new("J"),
            InputButton::KbKeyK => SmolStr::new("K"),
            InputButton::KbKeyL => SmolStr::new("L"),
            InputButton::KbKeyM => SmolStr::new("M"),
            InputButton::KbKeyN => SmolStr::new("N"),
            InputButton::KbKeyO => SmolStr::new("O"),
            InputButton::KbKeyP => SmolStr::new("P"),
            InputButton::KbKeyQ => SmolStr::new("Q"),
            InputButton::KbKeyR => SmolStr::new("R"),
            InputButton::KbKeyS => SmolStr::new("S"),
            InputButton::KbKeyT => SmolStr::new("T"),
            InputButton::KbKeyU => SmolStr::new("U"),
            InputButton::KbKeyV => SmolStr::new("V"),
            InputButton::KbKeyW => SmolStr::new("W"),
            InputButton::KbKeyX => SmolStr::new("X"),
            InputButton::KbKeyY => SmolStr::new("Y"),
            InputButton::KbKeyZ => SmolStr::new("Z"),
            InputButton::KbMinus => SmolStr::new("-"),
            InputButton::KbPeriod => SmolStr::new("."),
            InputButton::KbQuote => SmolStr::new("\""),
            InputButton::KbSemicolon => SmolStr::new(";"),
            InputButton::KbSlash => SmolStr::new("/"),
            InputButton::KbAltLeft => SmolStr::new("LAlt"),
            InputButton::KbAltRight => SmolStr::new("RAlt"),
            InputButton::KbBackspace => SmolStr::new("Backspace"),
            InputButton::KbCapsLock => SmolStr::new("Caps Lock"),
            InputButton::KbContextMenu => SmolStr::new("Menu"),
            InputButton::KbControlLeft => SmolStr::new("LCtrl"),
            InputButton::KbControlRight => SmolStr::new("RCtrl"),
            InputButton::KbEnter => SmolStr::new("Enter"),
            InputButton::KbShiftLeft => SmolStr::new("LShift"),
            InputButton::KbShiftRight => SmolStr::new("RShift"),
            InputButton::KbSpace => SmolStr::new("Space"),
            InputButton::KbTab => SmolStr::new("Tab"),
            InputButton::KbConvert => SmolStr::new("Convert"),
            InputButton::KbKanaMode => SmolStr::new("Kana Mode"),
            InputButton::KbLang1 => SmolStr::new("Lang 1"),
            InputButton::KbLang2 => SmolStr::new("Lang 2"),
            InputButton::KbLang3 => SmolStr::new("Lang 3"),
            InputButton::KbLang4 => SmolStr::new("Lang 4"),
            InputButton::KbLang5 => SmolStr::new("Lang 5"),
            InputButton::KbNonConvert => SmolStr::new("NonConvert"),
            InputButton::KbDelete => SmolStr::new("Del"),
            InputButton::KbEnd => SmolStr::new("End"),
            InputButton::KbHelp => SmolStr::new("Help"),
            InputButton::KbHome => SmolStr::new("Home"),
            InputButton::KbInsert => SmolStr::new("Ins"),
            InputButton::KbPageDown => SmolStr::new("PgDown"),
            InputButton::KbPageUp => SmolStr::new("PgUp"),
            InputButton::KbArrowDown => SmolStr::new("Down"),
            InputButton::KbArrowLeft => SmolStr::new("Left"),
            InputButton::KbArrowRight => SmolStr::new("Right"),
            InputButton::KbArrowUp => SmolStr::new("Up"),
            InputButton::KbNumLock => SmolStr::new("Num Lock"),
            InputButton::KbNumpad0 => SmolStr::new("Num 0"),
            InputButton::KbNumpad1 => SmolStr::new("Num 1"),
            InputButton::KbNumpad2 => SmolStr::new("Num 2"),
            InputButton::KbNumpad3 => SmolStr::new("Num 3"),
            InputButton::KbNumpad4 => SmolStr::new("Num 4"),
            InputButton::KbNumpad5 => SmolStr::new("Num 5"),
            InputButton::KbNumpad6 => SmolStr::new("Num 6"),
            InputButton::KbNumpad7 => SmolStr::new("Num 7"),
            InputButton::KbNumpad8 => SmolStr::new("Num 8"),
            InputButton::KbNumpad9 => SmolStr::new("Num 9"),
            InputButton::KbNumpadAdd => SmolStr::new("Num +"),
            InputButton::KbNumpadBackspace => SmolStr::new("Num Backspace"),
            InputButton::KbNumpadClear => SmolStr::new("Num Clear"),
            InputButton::KbNumpadClearEntry => SmolStr::new("Num Clr Entry"),
            InputButton::KbNumpadComma => SmolStr::new("Num ,"),
            InputButton::KbNumpadDecimal => SmolStr::new("Num ."),
            InputButton::KbNumpadDivide => SmolStr::new("Num /"),
            InputButton::KbNumpadEnter => SmolStr::new("Num Enter"),
            InputButton::KbNumpadEqual => SmolStr::new("Num ="),
            InputButton::KbNumpadHash => SmolStr::new("Num #"),
            InputButton::KbNumpadMemoryAdd => SmolStr::new("Num M+"),
            InputButton::KbNumpadMemoryClear => SmolStr::new("Num MC"),
            InputButton::KbNumpadMemoryRecall => SmolStr::new("Num MR"),
            InputButton::KbNumpadMemoryStore => SmolStr::new("Num MS"),
            InputButton::KbNumpadMemorySubtract => SmolStr::new("Num M-"),
            InputButton::KbNumpadMultiply => SmolStr::new("Num *"),
            InputButton::KbNumpadParenLeft => SmolStr::new("Num ("),
            InputButton::KbNumpadParenRight => SmolStr::new("Num )"),
            InputButton::KbNumpadStar => SmolStr::new("Num *"),
            InputButton::KbNumpadSubtract => SmolStr::new("Num -"),
            InputButton::KbEscape => SmolStr::new("Esc"),
            InputButton::KbFn => SmolStr::new("Fn"),
            InputButton::KbFnLock => SmolStr::new("FnLock"),
            InputButton::KbPrintScreen => SmolStr::new("Print Screen"),
            InputButton::KbScrollLock => SmolStr::new("Scroll Lock"),
            InputButton::KbPause => SmolStr::new("Pause"),
            InputButton::KbBrowserBack => SmolStr::new("Back"),
            InputButton::KbBrowserFavorites => SmolStr::new("Fav"),
            InputButton::KbBrowserForward => SmolStr::new("Forward"),
            InputButton::KbBrowserHome => SmolStr::new("Home"),
            InputButton::KbBrowserRefresh => SmolStr::new("Refresh"),
            InputButton::KbBrowserSearch => SmolStr::new("Search"),
            InputButton::KbBrowserStop => SmolStr::new("Stop"),
            InputButton::KbEject => SmolStr::new("Eject"),
            InputButton::KbLaunchApp1 => SmolStr::new("App 1"),
            InputButton::KbLaunchApp2 => SmolStr::new("App 2"),
            InputButton::KbLaunchMail => SmolStr::new("Mail"),
            InputButton::KbMediaPlayPause => SmolStr::new("Play/Pause"),
            InputButton::KbMediaSelect => SmolStr::new("Select"),
            InputButton::KbMediaStop => SmolStr::new("Stop"),
            InputButton::KbMediaTrackNext => SmolStr::new("Next Track"),
            InputButton::KbMediaTrackPrevious => SmolStr::new("Previous Track"),
            InputButton::KbPower => SmolStr::new("Power"),
            InputButton::KbSleep => SmolStr::new("Sleep"),
            InputButton::KbAudioVolumeDown => SmolStr::new("Vol Down"),
            InputButton::KbAudioVolumeMute => SmolStr::new("Vol Mute"),
            InputButton::KbAudioVolumeUp => SmolStr::new("Vol Up"),
            InputButton::KbWakeUp => SmolStr::new("Wake Up"),
            InputButton::KbHyper => SmolStr::new("Hyper"),
            InputButton::KbTurbo => SmolStr::new("Turbo"),
            InputButton::KbAbort => SmolStr::new("Abort"),
            InputButton::KbResume => SmolStr::new("Resume"),
            InputButton::KbSuspend => SmolStr::new("Suspend"),
            InputButton::KbAgain => SmolStr::new("Again"),
            InputButton::KbCopy => SmolStr::new("Copy"),
            InputButton::KbCut => SmolStr::new("Cut"),
            InputButton::KbFind => SmolStr::new("Find"),
            InputButton::KbOpen => SmolStr::new("Open"),
            InputButton::KbPaste => SmolStr::new("Paste"),
            InputButton::KbProps => SmolStr::new("Props"),
            InputButton::KbSelect => SmolStr::new("Select"),
            InputButton::KbUndo => SmolStr::new("Undo"),
            InputButton::KbHiragana => SmolStr::new("Hiragana"),
            InputButton::KbKatakana => SmolStr::new("Katakana"),
            InputButton::KbF1 => SmolStr::new("F1"),
            InputButton::KbF2 => SmolStr::new("F2"),
            InputButton::KbF3 => SmolStr::new("F3"),
            InputButton::KbF4 => SmolStr::new("F4"),
            InputButton::KbF5 => SmolStr::new("F5"),
            InputButton::KbF6 => SmolStr::new("F6"),
            InputButton::KbF7 => SmolStr::new("F7"),
            InputButton::KbF8 => SmolStr::new("F8"),
            InputButton::KbF9 => SmolStr::new("F9"),
            InputButton::KbF10 => SmolStr::new("F10"),
            InputButton::KbF11 => SmolStr::new("F11"),
            InputButton::KbF12 => SmolStr::new("F12"),
            InputButton::KbF13 => SmolStr::new("F13"),
            InputButton::KbF14 => SmolStr::new("F14"),
            InputButton::KbF15 => SmolStr::new("F15"),
            InputButton::KbF16 => SmolStr::new("F16"),
            InputButton::KbF17 => SmolStr::new("F17"),
            InputButton::KbF18 => SmolStr::new("F18"),
            InputButton::KbF19 => SmolStr::new("F19"),
            InputButton::KbF20 => SmolStr::new("F20"),
            InputButton::KbF21 => SmolStr::new("F21"),
            InputButton::KbF22 => SmolStr::new("F22"),
            InputButton::KbF23 => SmolStr::new("F23"),
            InputButton::KbF24 => SmolStr::new("F24"),
            InputButton::KbF25 => SmolStr::new("F25"),
            InputButton::KbF26 => SmolStr::new("F26"),
            InputButton::KbF27 => SmolStr::new("F27"),
            InputButton::KbF28 => SmolStr::new("F28"),
            InputButton::KbF29 => SmolStr::new("F29"),
            InputButton::KbF30 => SmolStr::new("F30"),
            InputButton::KbF31 => SmolStr::new("F31"),
            InputButton::KbF32 => SmolStr::new("F32"),
            InputButton::KbF33 => SmolStr::new("F33"),
            InputButton::KbF34 => SmolStr::new("F34"),
            InputButton::KbF35 => SmolStr::new("F35"),
            InputButton::MouseLeft => SmolStr::new("Mouse Left"),
            InputButton::MouseRight => SmolStr::new("Mouse Right"),
            InputButton::MouseMiddle => SmolStr::new("Mouse Middle"),
            InputButton::MouseBack => SmolStr::new("Mouse Back"),
            InputButton::MouseForward => SmolStr::new("Mouse Forward"),
            InputButton::WheelUp => SmolStr::new("Wheel Up"),
            InputButton::WheelDown => SmolStr::new("Wheel Down"),
            InputButton::WheelLeft => SmolStr::new("Wheel Left"),
            InputButton::WheelRight => SmolStr::new("Wheel Right"),
        }
    }
}
