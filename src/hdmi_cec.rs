#[repr(C)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    cec_cr: CecCr,
    cec_cfgr: CecCfgr,
    cec_txdr: CecTxdr,
    cec_rxdr: CecRxdr,
    cec_isr: CecIsr,
    cec_ier: CecIer,
}
impl RegisterBlock {
    #[doc = "0x00 - CEC control register"]
    #[inline(always)]
    pub const fn cec_cr(&self) -> &CecCr {
        &self.cec_cr
    }
    #[doc = "0x04 - CEC configuration register"]
    #[inline(always)]
    pub const fn cec_cfgr(&self) -> &CecCfgr {
        &self.cec_cfgr
    }
    #[doc = "0x08 - CEC Tx data register"]
    #[inline(always)]
    pub const fn cec_txdr(&self) -> &CecTxdr {
        &self.cec_txdr
    }
    #[doc = "0x0c - CEC Rx Data Register"]
    #[inline(always)]
    pub const fn cec_rxdr(&self) -> &CecRxdr {
        &self.cec_rxdr
    }
    #[doc = "0x10 - CEC Interrupt and Status Register"]
    #[inline(always)]
    pub const fn cec_isr(&self) -> &CecIsr {
        &self.cec_isr
    }
    #[doc = "0x14 - CEC interrupt enable register"]
    #[inline(always)]
    pub const fn cec_ier(&self) -> &CecIer {
        &self.cec_ier
    }
}
#[doc = "CEC_CR (rw) register accessor: CEC control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cec_cr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cec_cr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cec_cr`] module"]
#[doc(alias = "CEC_CR")]
pub type CecCr = crate::Reg<cec_cr::CecCrSpec>;
#[doc = "CEC control register"]
pub mod cec_cr;
#[doc = "CEC_CFGR (rw) register accessor: CEC configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`cec_cfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cec_cfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cec_cfgr`] module"]
#[doc(alias = "CEC_CFGR")]
pub type CecCfgr = crate::Reg<cec_cfgr::CecCfgrSpec>;
#[doc = "CEC configuration register"]
pub mod cec_cfgr;
#[doc = "CEC_TXDR (w) register accessor: CEC Tx data register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cec_txdr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cec_txdr`] module"]
#[doc(alias = "CEC_TXDR")]
pub type CecTxdr = crate::Reg<cec_txdr::CecTxdrSpec>;
#[doc = "CEC Tx data register"]
pub mod cec_txdr;
#[doc = "CEC_RXDR (r) register accessor: CEC Rx Data Register\n\nYou can [`read`](crate::Reg::read) this register and get [`cec_rxdr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cec_rxdr`] module"]
#[doc(alias = "CEC_RXDR")]
pub type CecRxdr = crate::Reg<cec_rxdr::CecRxdrSpec>;
#[doc = "CEC Rx Data Register"]
pub mod cec_rxdr;
#[doc = "CEC_ISR (rw) register accessor: CEC Interrupt and Status Register\n\nYou can [`read`](crate::Reg::read) this register and get [`cec_isr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cec_isr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cec_isr`] module"]
#[doc(alias = "CEC_ISR")]
pub type CecIsr = crate::Reg<cec_isr::CecIsrSpec>;
#[doc = "CEC Interrupt and Status Register"]
pub mod cec_isr;
#[doc = "CEC_IER (rw) register accessor: CEC interrupt enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`cec_ier::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cec_ier::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cec_ier`] module"]
#[doc(alias = "CEC_IER")]
pub type CecIer = crate::Reg<cec_ier::CecIerSpec>;
#[doc = "CEC interrupt enable register"]
pub mod cec_ier;
