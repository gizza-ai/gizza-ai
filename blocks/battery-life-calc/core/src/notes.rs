//! Notes about the result. The notes about how the input was read are made in `read`.
use crate::read::{Kind, Quantity, YEAR_HOURS};
use crate::{show, Answer, Solved};

pub const CAUTION: &str = "This is an estimate. The real runtime is shorter at high currents, in the cold and with an old battery.";
/// From this runtime on, self-discharge matters more than the load.
pub const LONG_YEARS: f64 = 10.0;
/// From this capacity in mAh on, it can be a power bank.
pub const POWER_BANK_MAH: f64 = 5000.0;

pub fn add(notes: &mut Vec<String>, a: &Answer, capacity: Option<Quantity>, load: Option<Kind>) {
    if let Some(c) = capacity.filter(|c| c.kind == Kind::Charge && c.milli && c.value * 1000.0 >= POWER_BANK_MAH) {
        power_bank(notes, a.volts, c.value, load == Some(Kind::Current));
    }
    // One battery cell or a pack for a vehicle has other voltages than these.
    if let Some(v) = a.volts.filter(|v| (100.0..=127.0).contains(v) || (220.0..=240.0).contains(v)) {
        notes.push(format!("{} V is a usual mains voltage. The voltage here must be that of the battery, also if an inverter is connected.", show::sig(v)));
    }
    if a.hours.is_some_and(|h| h > LONG_YEARS * YEAR_HOURS) && matches!(a.solved, Solved::Runtime | Solved::Capacity) {
        notes.push("This is more than 10 years. Self-discharge and ageing are not in the calculation, and over such a time they can empty the battery before the load does.".into());
    }
}

fn power_bank(notes: &mut Vec<String>, volts: Option<f64>, ah: f64, by_current: bool) {
    const START: &str = "If this is a power bank: its mAh are usually counted at the 3.7 V of the cell inside, not at the 5 V output.";
    match volts {
        None if by_current => notes.push(format!("{START} For a device at the 5 V output, enter 3.7 V as the voltage and the load in W.")),
        Some(v) if (3.6..=3.85).contains(&v) => {
            let load = if by_current { " For a device at the 5 V output, enter the load in W." } else { "" };
            notes.push(format!("{START} The same energy is {} at 5 V, before losses.{load}", show::charge(ah * v / 5.0, true)));
        }
        Some(v) if (4.75..=5.25).contains(&v) => notes.push(format!("{START} Then enter 3.7 V as the voltage, or the Wh that are printed on it as the capacity.")),
        _ => {}
    }
}
