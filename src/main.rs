#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]

use panic_halt as _;
use core::cell;

const PRESCALER: u32 = 1024;
const TIMER_COUNTS: u32 = 125;
const ATMEGA328P_FREQ: u32 = 16_000;
const MILLIS_INCREMENT: u32 = PRESCALER * TIMER_COUNTS / ATMEGA328P_FREQ;

static MILLIS_COUNTER: avr_device::interrupt::Mutex<cell::Cell<u32>> =
    avr_device::interrupt::Mutex::new(cell::Cell::new(0));

#[avr_device::interrupt(atmega328p)]
fn TIMER0_COMPA() {
    avr_device::interrupt::free(|cs| {
        let counter_cell = MILLIS_COUNTER.borrow(cs);
        let counter = counter_cell.get();
        counter_cell.set(counter + MILLIS_INCREMENT);
    });
}

fn millis() -> u32 {
    avr_device::interrupt::free(|cs| {
        MILLIS_COUNTER.borrow(cs).get()
    })
}

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let tc0 = dp.TC0;
    tc0.tccr0a().write(|w| w.wgm0().ctc()); // check timer on compare match
    tc0.ocr0a().write(|w| unsafe { w.bits(TIMER_COUNTS as u8) });
    tc0.tccr0b().write(|w| match PRESCALER {
        8 => w.cs0().prescale_8(),
        64 => w.cs0().prescale_64(),
        256 => w.cs0().prescale_256(),
        1024 => w.cs0().prescale_1024(),
        _ => panic!(),
    });
    tc0.timsk0().write(|w| w.ocie0a().set_bit());

    avr_device::interrupt::free(|cs| {
        MILLIS_COUNTER.borrow(cs).set(0);
    });

    // Enable interrupts globally
    unsafe { avr_device::interrupt::enable() }; 

    let mut led1 = pins.d13.into_output();
    let mut led2 = pins.d12.into_output();
    let mut led3 = pins.d7.into_output();

    let mut led_time1: u32 = 0;
    let mut led_time2: u32 = 0;
    let mut led_time3: u32 = 0;

    loop {
        let now = millis();

        if now - led_time1 >= 500 {
            led_time1 = now;
            led1.toggle();
        }

        if now - led_time2 >= 250 {
            led_time2 = now;
            led2.toggle();
        }

        if now - led_time3 >= 150 {
            led_time3 = now;
            led3.toggle();
        }
    }
}
