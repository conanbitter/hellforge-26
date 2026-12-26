use pastey::paste;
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
        keys { $($key:ident => $key_name:literal),* $(,)? }
        other { $($other:ident => $other_name:literal),* $(,)? }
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
                pub const fn to_code(self) -> usize {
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

                pub const fn name(self)->&'static str{
                    match self {
                        $(Self::[<Kb $key>] => $key_name,)*
                        $(Self::$other => $other_name,)*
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
        Backquote            => "~",
        Backslash            => "\\",
        BracketLeft          => "[",
        BracketRight         => "]",
        Comma                => ",",

        Digit0               => "0",
        Digit1               => "1",
        Digit2               => "2",
        Digit3               => "3",
        Digit4               => "4",
        Digit5               => "5",
        Digit6               => "6",
        Digit7               => "7",
        Digit8               => "8",
        Digit9               => "9",

        Equal                => "=",
        IntlBackslash        => "\\",
        IntlRo               => "Ro",
        IntlYen              => "Yen",

        KeyA                 => "A",
        KeyB                 => "B",
        KeyC                 => "C",
        KeyD                 => "D",
        KeyE                 => "E",
        KeyF                 => "F",
        KeyG                 => "G",
        KeyH                 => "H",
        KeyI                 => "I",
        KeyJ                 => "J",
        KeyK                 => "K",
        KeyL                 => "L",
        KeyM                 => "M",
        KeyN                 => "N",
        KeyO                 => "O",
        KeyP                 => "P",
        KeyQ                 => "Q",
        KeyR                 => "R",
        KeyS                 => "S",
        KeyT                 => "T",
        KeyU                 => "U",
        KeyV                 => "V",
        KeyW                 => "W",
        KeyX                 => "X",
        KeyY                 => "Y",
        KeyZ                 => "Z",

        Minus                => "-",
        Period               => ".",
        Quote                => "\"",
        Semicolon            => ";",
        Slash                => "/",
        AltLeft              => "LAlt",
        AltRight             => "RAlt",
        Backspace            => "Backspace",
        CapsLock             => "Caps Lock",
        ContextMenu          => "Menu",
        ControlLeft          => "LCtrl",
        ControlRight         => "RCtrl",
        Enter                => "Enter",
        ShiftLeft            => "LShift",
        ShiftRight           => "RShift",
        Space                => "Space",
        Tab                  => "Tab",
        Convert              => "Convert",
        KanaMode             => "Kana Mode",
        Lang1                => "Lang 1",
        Lang2                => "Lang 2",
        Lang3                => "Lang 3",
        Lang4                => "Lang 4",
        Lang5                => "Lang 5",
        NonConvert           => "NonConvert",
        Delete               => "Del",
        End                  => "End",
        Help                 => "Help",
        Home                 => "Home",
        Insert               => "Ins",
        PageDown             => "PgDown",
        PageUp               => "PgUp",

        ArrowDown            => "Down",
        ArrowLeft            => "Left",
        ArrowRight           => "Right",
        ArrowUp              => "Up",

        NumLock              => "Num Lock",
        Numpad0              => "Num 0",
        Numpad1              => "Num 1",
        Numpad2              => "Num 2",
        Numpad3              => "Num 3",
        Numpad4              => "Num 4",
        Numpad5              => "Num 5",
        Numpad6              => "Num 6",
        Numpad7              => "Num 7",
        Numpad8              => "Num 8",
        Numpad9              => "Num 9",
        NumpadAdd            => "Num +",
        NumpadBackspace      => "Num Backspace",
        NumpadClear          => "Num Clear",
        NumpadClearEntry     => "Num Clr Entry",
        NumpadComma          => "Num ,",
        NumpadDecimal        => "Num .",
        NumpadDivide         => "Num /",
        NumpadEnter          => "Num Enter",
        NumpadEqual          => "Num =",
        NumpadHash           => "Num #",
        NumpadMemoryAdd      => "Num M+",
        NumpadMemoryClear    => "Num MC",
        NumpadMemoryRecall   => "Num MR",
        NumpadMemoryStore    => "Num MS",
        NumpadMemorySubtract => "Num M-",
        NumpadMultiply       => "Num *",
        NumpadParenLeft      => "Num (",
        NumpadParenRight     => "Num )",
        NumpadStar           => "Num *",
        NumpadSubtract       => "Num -",

        Escape               => "Esc",
        Fn                   => "Fn",
        FnLock               => "FnLock",
        PrintScreen          => "Print Screen",
        ScrollLock           => "Scroll Lock",
        Pause                => "Pause",
        BrowserBack          => "Back",
        BrowserFavorites     => "Fav",
        BrowserForward       => "Forward",
        BrowserHome          => "Home",
        BrowserRefresh       => "Refresh",
        BrowserSearch        => "Search",
        BrowserStop          => "Stop",
        Eject                => "Eject",
        LaunchApp1           => "App 1",
        LaunchApp2           => "App 2",
        LaunchMail           => "Mail",
        MediaPlayPause       => "Play/Pause",
        MediaSelect          => "Select",
        MediaStop            => "Stop",
        MediaTrackNext       => "Next Track",
        MediaTrackPrevious   => "Previous Track",
        Power                => "Power",
        Sleep                => "Sleep",
        AudioVolumeDown      => "Vol Down",
        AudioVolumeMute      => "Vol Mute",
        AudioVolumeUp        => "Vol Up",
        WakeUp               => "Wake Up",
        Hyper                => "Hyper",
        Turbo                => "Turbo",
        Abort                => "Abort",
        Resume               => "Resume",
        Suspend              => "Suspend",
        Again                => "Again",
        Copy                 => "Copy",
        Cut                  => "Cut",
        Find                 => "Find",
        Open                 => "Open",
        Paste                => "Paste",
        Props                => "Props",
        Select               => "Select",
        Undo                 => "Undo",
        Hiragana             => "Hiragana",
        Katakana             => "Katakana",

        F1                   => "F1",
        F2                   => "F2",
        F3                   => "F3",
        F4                   => "F4",
        F5                   => "F5",
        F6                   => "F6",
        F7                   => "F7",
        F8                   => "F8",
        F9                   => "F9",
        F10                  => "F10",
        F11                  => "F11",
        F12                  => "F12",
        F13                  => "F13",
        F14                  => "F14",
        F15                  => "F15",
        F16                  => "F16",
        F17                  => "F17",
        F18                  => "F18",
        F19                  => "F19",
        F20                  => "F20",
        F21                  => "F21",
        F22                  => "F22",
        F23                  => "F23",
        F24                  => "F24",
        F25                  => "F25",
        F26                  => "F26",
        F27                  => "F27",
        F28                  => "F28",
        F29                  => "F29",
        F30                  => "F30",
        F31                  => "F31",
        F32                  => "F32",
        F33                  => "F33",
        F34                  => "F34",
        F35                  => "F35",

        SuperLeft            => "SupLeft",
        SuperRight           => "SupRight",
    }

    other {
        MouseLeft => "Mouse Left",
        MouseRight => "Mouse Right",
        MouseMiddle => "Mouse Middle",
        MouseBack => "Mouse Back",
        MouseForward => "Mouse Forward",
        WheelUp => "Wheel Up",
        WheelDown => "Wheel Down",
        WheelLeft => "Wheel Left",
        WheelRight => "Wheel Right",
    }
}
