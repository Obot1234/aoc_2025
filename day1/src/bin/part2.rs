#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use test::data::INPUT_DATA;


use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::{Duration, Instant};

use esp_println::println;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    // generator version: 1.0.1

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);
    
    loop {
        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_millis(2000) {
        }
        println!("letsgo");
        let initital_start = Instant::now();
        let mut total = 50;
        let mut rots_to_zero = 0;
        for line in INPUT_DATA.lines() {
            let mut val: i32 = line[1..].parse().unwrap();
            println!("{line}");
            rots_to_zero += val/100;
            val = val % 100;
            println!("{val}:{rots_to_zero}");
            if line.starts_with("L") {
                val = -val;
                //let prev_100 = total / 100;
                //total += val;
                //let new_100 = total / 100;
                //rots_to_zero += new_100 - prev_100;
                //println!("{total}:{prev_100}:{new_100}:{rots_to_zero}")
            }else {
                //let prev_100 = (total - 1) / 100;
                //total -= val;
                //let new_100 = (total - 1) / 100;
                //rots_to_zero += prev_100 - new_100;
                //println!("{total}:{prev_100}:{new_100}:{rots_to_zero}")
            }
            total += val;
            if (total+100) % 100 != total {
                rots_to_zero += 1;
                total = (total+100) % 100;
            }
        }
        println!("{rots_to_zero}");
        let elapsed = initital_start.elapsed().as_millis();
        println!("{elapsed}");
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.0.0/examples/src/bin
}