#![no_main]
#![no_std]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use core::time::Duration;
use log::info;
use uefi::prelude::*;
use uefi::proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput};
use uefi::{Result, boot};

#[derive(Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
}

impl Point {
    fn new(x: f32, y: f32) -> Self {
        Self{x, y}
    }
}

struct Buffer {
    width: usize,
    height: usize,
    pixels: Vec<BltPixel>,
}

impl Buffer {

    // Create a new `Buffer``
    fn new(width: usize, height: usize) -> Self{
        Buffer{
            width,
            height,
            pixels: vec![BltPixel::new(0, 0, 0); width * height],
        }
    }

    // Get single pixel
    fn pixel(&mut self, x: usize, y: usize) -> Option<&mut BltPixel> {
        self.pixels.get_mut(y * self.width + x)
    }

    // Blit the buffer to the framebuffer
    fn blit(&self, gop: &mut GraphicsOutput) -> Result {
        gop.blt( BltOp::BufferToVideo { 
            buffer: &self.pixels, 
            src: BltRegion::Full, 
            dest: (0,0), 
            dims: (self.width, self.height) 
        })
    }

    //Update one pixel to framebuffer
    fn blit_pixel(&self, gop: &mut GraphicsOutput, coords: (usize, usize)) -> Result {
        gop.blt( BltOp::BufferToVideo { 
            buffer: &self.pixels, 
            src: BltRegion::SubRectangle {
                 coords, 
                 px_stride: self.width 
            }, 
            dest: coords, 
            dims: (1, 1) 
        })
    }
}

fn draw_mandelbrot() -> Result {
    // Open Graphics Output Proctocol (GOP)
    let gop_handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle)?;

    // Create framebuffer
    let (width, height) = gop.current_mode_info().resolution();
    let mut buffer = Buffer::new(width, height);

    // Clear framebuffer
    {
        #[derive(Clone, Copy)]
        struct Complex {
            real: f32,
            imag: f32
        };

        impl Complex {
            fn new(real: f32, imag: f32) -> Self {
                Self {
                    real, imag
                }
            }

            fn add(self, other: Self) -> Self {
                Self::new(self.real + other.real, self.imag + other.imag)
            }

            fn addc(self, other: f32) -> Self {
                self.add(Self::new(other, other))
            }

            fn mul(self, other: Self) -> Self {
                Self::new(self.real * other.real - self.imag * other.imag, self.real * other.imag + self.imag * other.real)
            }

            fn mulc(self, other: f32) -> Self{
                Self::new(self.real * other, self.imag * other)
            }

            fn mag2(self) -> f32 {
                self.real * self.real + self.imag * self.imag
            }
        }
        
        for t in 0.. {
            for iy in (0..height).step_by(10) {
                for ix in (0..width).step_by(10) {
                    let mut c = Complex::new(
                        ix as f32 / height as f32,
                        iy as f32 / height as f32
                    ).mulc(2.0).addc(-1.0);
                    let a = t as f32 * 0.2;
                    c.real -= 1.0;
                    c = Complex::new(
                        c.real * libm::cosf(a) + c.imag * libm::sinf(a),
                        c.real * -libm::sinf(a) + c.imag * libm::cosf(a)
                    );
                    
                    let mut z = c;
                    let mut i = 0;
                    for ii in 0..100 {
                        z = z.mul(z).add(c);
                        if z.mag2() > 10.0 {
                            break;
                        }
                        i += 1;
                    }
                    
                    let pixel = buffer.pixel(ix, iy).unwrap();
                    
                    if i == 100 {
                        pixel.red = 0u8;
                        pixel.green = 0u8;
                        pixel.blue = 0u8;
                    } else {
                        let d: f32 = i as f32 / 5.0;
                        pixel.red = ((libm::cosf(d) * 0.5 + 0.5) * 255.0) as u8;
                        pixel.green = ((libm::cosf(d + 2.0) * 0.5 + 0.5) * 255.0) as u8;
                        pixel.blue = ((libm::cosf(d + 4.0) * 0.5 + 0.5) * 255.0) as u8;
                    }
                }

                // if iy % 50 == 49 {
                //     buffer.blit(&mut gop);
                // }
            }
            buffer.blit(&mut gop);
        }

    
    }
    Ok(())
}

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();
    info!("UEFI GOP Mandelbrot Application Start!");

    // Disable watchdog timeout(default is 300s)
    uefi::boot::set_watchdog_timer(0, 0x100000, None);

    draw_mandelbrot();

    boot::stall(Duration::from_secs(5));
    Status::SUCCESS
}
