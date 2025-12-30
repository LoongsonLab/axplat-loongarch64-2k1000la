
use loongArch64::register::*;

const LIOINTC_INTC_CHIP_START    :usize  =  0x20;
const LIOINTC_REG_INTC_STATUS    :usize  =  LIOINTC_INTC_CHIP_START + 0x00;
const LIOINTC_REG_INTC_EN_STATUS :usize  =  LIOINTC_INTC_CHIP_START + 0x04;
const LIOINTC_REG_INTC_ENABLE    :usize  =  LIOINTC_INTC_CHIP_START + 0x08;
const LIOINTC_REG_INTC_DISABLE   :usize  =  LIOINTC_INTC_CHIP_START + 0x0c;
const LIOINTC_REG_INTC_POL       :usize  =  LIOINTC_INTC_CHIP_START + 0x10;
const LIOINTC_REG_INTC_EDGE      :usize  =  LIOINTC_INTC_CHIP_START + 0x14;
const LIOINTC_REG_BOUNCE         :usize  =  LIOINTC_INTC_CHIP_START + 0x18;
const LIOINTC_REG_INTC_AUTO      :usize  =  LIOINTC_INTC_CHIP_START + 0x1c;


const LIOINTC_SHIFT_INTX: usize = 4;
const VEC_COUNT: usize = 64;

const LIOINTC_MMIO_BASE: usize = 0xffff_ffc0_0000_0000 + 0x1fe01400;
const LIOINTC0_MMIO_BASE: usize = LIOINTC_MMIO_BASE;
const LIOINTC1_MMIO_BASE: usize = LIOINTC_MMIO_BASE + 0x40;
const LIOINTC_COREISR_BASE: usize = 0xffff_ffc0_0000_0000 + 0x1fe01040;

pub(crate) const LIOINTC_IRQ:usize = 2;


fn irq_route_register(idx: usize) -> usize {
    LIOINTC_MMIO_BASE + 0x00 + if (idx) > 31 { 0x40 } else {0} + ((idx) % 32)
}

fn irq_intisr_register(idx: usize) -> usize {
    LIOINTC_MMIO_BASE + 0x20 + if (idx) > 31 { 0x40 } else {0}
}

fn irq_inten_register(idx: usize) -> usize {
    LIOINTC_MMIO_BASE + 0x24 + if (idx) > 31 { 0x40 } else {0}
}

fn irq_inten_set_register(idx: usize) -> usize {
    LIOINTC_MMIO_BASE + 0x28 + if (idx) > 31 { 0x40 } else {0}
}

fn irq_inten_clr_register(idx: usize) -> usize {
    LIOINTC_MMIO_BASE + 0x2c + if (idx) > 31 { 0x40 } else {0}
}

fn irq_intpol_register(idx: usize) -> usize {
    LIOINTC_MMIO_BASE + 0x30 + if (idx) > 31 { 0x40 } else {0}
}

fn irq_intedge_register(idx: usize) -> usize {
    LIOINTC_MMIO_BASE + 0x34 + if (idx) > 31 { 0x40 } else {0}
}

fn irq_intbounce_register(idx: usize) -> usize {
    LIOINTC_MMIO_BASE + 0x38 + if (idx) > 31 { 0x40 } else {0}
}

fn irq_intauto_register(idx: usize) -> usize {
    LIOINTC_MMIO_BASE + 0x3c + if (idx) > 31 { 0x40 } else {0}
}

fn irq_coreisr_register0(idx: usize) -> usize {
    LIOINTC_COREISR_BASE + (idx) * 0x100
}

fn irq_coreisr_register1(idx: usize) -> usize {
    LIOINTC_COREISR_BASE + 8 + (idx) * 0x100
}

fn read_w(addr: usize) -> u32 {
    unsafe { (addr as *mut u32).read_volatile() }
}

fn write_w(addr: usize, val: u32) {
    unsafe {
        (addr as *mut u32).write_volatile(val);
    }
}

fn write_b(addr: usize, val: u8) {
    unsafe {
        (addr as *mut u8).write_volatile(val);
    }
}

pub fn lioint_corex_inty(x: usize, y:usize) -> usize {
    (1 << x) | (1 << (y + LIOINTC_SHIFT_INTX))
}


pub fn init() {

    let old_value = ecfg::read().lie();
    let new_value = old_value | ecfg::LineBasedInterrupt::HWI0;
    ecfg::set_lie(new_value);

    for i in 0..VEC_COUNT {
        write_b(irq_route_register(i), lioint_corex_inty(0, 0) as u8);
    }

    // disable all IRQs
    write_w(LIOINTC0_MMIO_BASE + LIOINTC_REG_INTC_DISABLE, 0xffffffff);
    write_w(LIOINTC1_MMIO_BASE + LIOINTC_REG_INTC_DISABLE, 0xffffffff);

    // set all IRQs to low level triggered
    write_w(LIOINTC0_MMIO_BASE + LIOINTC_REG_INTC_POL, 0x0);
    write_w(LIOINTC1_MMIO_BASE + LIOINTC_REG_INTC_POL, 0x0);
    write_w(LIOINTC0_MMIO_BASE + LIOINTC_REG_INTC_EDGE, 0x0);
    write_w(LIOINTC1_MMIO_BASE + LIOINTC_REG_INTC_EDGE, 0x0);

    // set all auto and bounce to 0
    write_w(LIOINTC0_MMIO_BASE + LIOINTC_REG_BOUNCE, 0x0);
    write_w(LIOINTC1_MMIO_BASE + LIOINTC_REG_BOUNCE, 0x0);
    write_w(LIOINTC0_MMIO_BASE + LIOINTC_REG_INTC_AUTO, 0x0);
    write_w(LIOINTC1_MMIO_BASE + LIOINTC_REG_INTC_AUTO, 0x0);
}


pub fn enable_irq(irq: usize) {
    let mut inte: u32 = read_w(irq_inten_set_register(irq));
    inte |= 1 << (irq % 32);
    write_w(irq_inten_set_register(irq), inte);
}
pub fn disable_irq(irq: usize) {
    let mut inte: u32 = read_w(irq_inten_clr_register(irq));
    inte |= 1 << (irq % 32);
    write_w(irq_inten_clr_register(irq), inte);
}

pub fn claim_irq() -> Option<usize> {
    let mut pending: u64;

    pending = read_w(irq_coreisr_register1(0)) as u64;
    pending <<= 32;
    pending |= read_w(irq_coreisr_register0(0)) as u64;

    if pending != 0 {
        let irq : u32 = pending.trailing_zeros();
        // clear current irq bit
        disable_irq(irq as usize);

        {
            let mut pending0: u64;
            pending0 = read_w(irq_coreisr_register1(0)) as u64;
            pending0 <<= 32;
            pending0 |= read_w(irq_coreisr_register0(0)) as u64;
            // trace!("disable_irq: {} ", pending0.trailing_zeros())
        }

        // return lsb first int source.
        pending &= !(1 << irq);
        let estat_is = estat::read().is();
        if pending == 0 {
            if estat::read().is() != 0 {
                let stat_mask = 0x3fc;
                unsafe {core::arch::asm!("csrxchg {}, {}, 0x5", in(reg) 0, in(reg) stat_mask);}
            }
        }
        Some(irq as usize)
    } else {
        None
    }
}

pub fn complete_irq(irq: usize) {
    if irq < 64 {
        enable_irq(irq);
    }
}
