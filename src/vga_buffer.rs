/*
 * implementation of a VGA buffer, and write methods for it
 */

use core::fmt;
use volatile::Volatile;
use lazy_static::lazy_static;
use spin::Mutex;


/*
 * a global Writer instance for print! & println!
 */

lazy_static! {
    pub static ref WRITER: Mutex<Writer> = Mutex::new(Writer {
        column_position: 0,
        color_code: ColorCode::new(Color::Yellow, Color::Black),
        buffer: unsafe { &mut *(0xb8000 as *mut Buffer) },
    });
}


/*
 * implementation of VGA buffer character-code -> color + ascii
 */

// standard color pallete of VGA text mode
#[allow(dead_code)] // allow some variants of enum to be unused
#[derive(Debug, Clone, Copy, PartialEq, Eq)] // allow copy semantics and printing of enum
#[repr(u8)] // represents enum in u8
pub enum Color {
    Black = 0,
    Blue = 1,
    Green = 2,
    Cyan = 3,
    Red = 4,
    Magenta = 5,
    Brown = 6,
    LightGray = 7,
    DarkGray = 8,
    LightBlue = 9,
    LightGreen = 10,
    LightCyan = 11,
    LightRed = 12,
    Pink = 13,
    Yellow = 14,
    White = 15,
}

// combines foreground and background color for full color code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)] // have same data layout as u8
struct ColorCode(u8);

impl ColorCode {
    fn new(foreground: Color, background: Color) -> ColorCode {
        ColorCode((background as u8) << 4 | (foreground as u8))
    }
}

// full screen character with ASCII character and its color
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)] // use C struct layout
struct ScreenChar {
    ascii_char: u8,
    color_code: ColorCode,
}

/*
 * implementation of buffer struct and writer class
 */

const BUFFER_HEIGHT: usize = 25;
const BUFFER_WIDTH: usize = 80;

// VGA text buffer struct
#[repr(transparent)]
struct Buffer {
    chars: [[Volatile<ScreenChar>; BUFFER_WIDTH]; BUFFER_HEIGHT],
}

//  writer that will write the characters to buffer
pub struct Writer {
    column_position: usize,
    color_code: ColorCode,
    buffer: &'static mut Buffer,
}

impl Writer {
    // writes an ASCII 
    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            // if newline
            b'\n' => self.new_line(),

            // else
            byte => {
                // wrap text
                if self.column_position >= BUFFER_WIDTH {
                    self.new_line();
                }

                let row = BUFFER_HEIGHT - 1;
                let col = self.column_position;
                let color_code = self.color_code;

                self.buffer.chars[row][col].write(ScreenChar {
                    ascii_char: byte,
                    color_code,
                });

                self.column_position += 1;
            }
        }
    }

    // writes a string to buffer by converting into bytes
    pub fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            match byte {
                // printable ASCII byte or newline
                0x20..=0x7e | b'\n' => self.write_byte(byte),

                // not part of printable ASCII range (prints ■)
                _ => self.write_byte(0xfe),
            }

        }
    }

    // shifts entire buffer one line up and top line gets deleted
    fn new_line(&mut self) {
        for row in 1..BUFFER_HEIGHT {
            for col in 0..BUFFER_WIDTH {
                let character = self.buffer.chars[row][col].read();
                self.buffer.chars[row - 1][col].write(character);
            }
        }

        self.clear_row(BUFFER_HEIGHT - 1);
        self.column_position = 0;
    }

    // clear row by overwriting using spaces
    fn clear_row(&mut self, row: usize) {
        let blank = ScreenChar {
            ascii_char: b' ',
            color_code: self.color_code,
        };
        for col in 0..BUFFER_WIDTH {
            self.buffer.chars[row][col].write(blank);
        }
    }
}

// allows us to use Rusts formatting macros -> write!() & writeln!()
impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result{
        self.write_string(s);
        Ok(())
    }
}

/*
 * macros for print!() & println!()
 */

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    WRITER.lock().write_fmt(args).unwrap();
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::vga_buffer::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

/*
 * test cases
 */

// test cases
#[test_case] // did println panic?
fn test_println_simple() {
    println!("test_println_simple output");
}

#[test_case]
fn test_println_many() {
    for _ in 0..200 {
        println!("test_println_many output");
    }
}

#[test_case] // did println! appear on the screen?
fn test_println_output() {
    let s = "Some test string that fits on a single line";
    println!("{}", s);
    for (i, c) in s.chars().enumerate() {
        let screen_char = WRITER.lock().buffer.chars[BUFFER_HEIGHT - 2][i].read();
        assert_eq!(char::from(screen_char.ascii_char), c);
    }
}