#[doc = "Register `CEC_ISR` reader"]
pub type R = crate::R<CecIsrSpec>;
#[doc = "Register `CEC_ISR` writer"]
pub type W = crate::W<CecIsrSpec>;
#[doc = "Field `RXBR` reader - Rx-Byte Received"]
pub type RxbrR = crate::BitReader;
#[doc = "Field `RXBR` writer - Rx-Byte Received"]
pub type RxbrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RXEND` reader - End Of Reception"]
pub type RxendR = crate::BitReader;
#[doc = "Field `RXEND` writer - End Of Reception"]
pub type RxendW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RXOVR` reader - Rx-Overrun"]
pub type RxovrR = crate::BitReader;
#[doc = "Field `RXOVR` writer - Rx-Overrun"]
pub type RxovrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BRE` reader - Rx-Bit Rising Error"]
pub type BreR = crate::BitReader;
#[doc = "Field `BRE` writer - Rx-Bit Rising Error"]
pub type BreW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SBPE` reader - Rx-Short Bit Period Error"]
pub type SbpeR = crate::BitReader;
#[doc = "Field `SBPE` writer - Rx-Short Bit Period Error"]
pub type SbpeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LBPE` reader - Rx-Long Bit Period Error"]
pub type LbpeR = crate::BitReader;
#[doc = "Field `LBPE` writer - Rx-Long Bit Period Error"]
pub type LbpeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RXACKE` reader - Rx-Missing Acknowledge"]
pub type RxackeR = crate::BitReader;
#[doc = "Field `RXACKE` writer - Rx-Missing Acknowledge"]
pub type RxackeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ARBLST` reader - Arbitration Lost"]
pub type ArblstR = crate::BitReader;
#[doc = "Field `ARBLST` writer - Arbitration Lost"]
pub type ArblstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXBR` reader - Tx-Byte Request"]
pub type TxbrR = crate::BitReader;
#[doc = "Field `TXBR` writer - Tx-Byte Request"]
pub type TxbrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXEND` reader - End of Transmission"]
pub type TxendR = crate::BitReader;
#[doc = "Field `TXEND` writer - End of Transmission"]
pub type TxendW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXUDR` reader - Tx-Buffer Underrun"]
pub type TxudrR = crate::BitReader;
#[doc = "Field `TXUDR` writer - Tx-Buffer Underrun"]
pub type TxudrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXERR` reader - Tx-Error"]
pub type TxerrR = crate::BitReader;
#[doc = "Field `TXERR` writer - Tx-Error"]
pub type TxerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXACKE` reader - Tx-Missing Acknowledge Error"]
pub type TxackeR = crate::BitReader;
#[doc = "Field `TXACKE` writer - Tx-Missing Acknowledge Error"]
pub type TxackeW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Rx-Byte Received"]
    #[inline(always)]
    pub fn rxbr(&self) -> RxbrR {
        RxbrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - End Of Reception"]
    #[inline(always)]
    pub fn rxend(&self) -> RxendR {
        RxendR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Rx-Overrun"]
    #[inline(always)]
    pub fn rxovr(&self) -> RxovrR {
        RxovrR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Rx-Bit Rising Error"]
    #[inline(always)]
    pub fn bre(&self) -> BreR {
        BreR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Rx-Short Bit Period Error"]
    #[inline(always)]
    pub fn sbpe(&self) -> SbpeR {
        SbpeR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Rx-Long Bit Period Error"]
    #[inline(always)]
    pub fn lbpe(&self) -> LbpeR {
        LbpeR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Rx-Missing Acknowledge"]
    #[inline(always)]
    pub fn rxacke(&self) -> RxackeR {
        RxackeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Arbitration Lost"]
    #[inline(always)]
    pub fn arblst(&self) -> ArblstR {
        ArblstR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Tx-Byte Request"]
    #[inline(always)]
    pub fn txbr(&self) -> TxbrR {
        TxbrR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - End of Transmission"]
    #[inline(always)]
    pub fn txend(&self) -> TxendR {
        TxendR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Tx-Buffer Underrun"]
    #[inline(always)]
    pub fn txudr(&self) -> TxudrR {
        TxudrR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Tx-Error"]
    #[inline(always)]
    pub fn txerr(&self) -> TxerrR {
        TxerrR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Tx-Missing Acknowledge Error"]
    #[inline(always)]
    pub fn txacke(&self) -> TxackeR {
        TxackeR::new(((self.bits >> 12) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CEC_ISR")
            .field("txacke", &self.txacke())
            .field("txerr", &self.txerr())
            .field("txudr", &self.txudr())
            .field("txend", &self.txend())
            .field("txbr", &self.txbr())
            .field("arblst", &self.arblst())
            .field("rxacke", &self.rxacke())
            .field("lbpe", &self.lbpe())
            .field("sbpe", &self.sbpe())
            .field("bre", &self.bre())
            .field("rxovr", &self.rxovr())
            .field("rxend", &self.rxend())
            .field("rxbr", &self.rxbr())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Rx-Byte Received"]
    #[inline(always)]
    pub fn rxbr(&mut self) -> RxbrW<CecIsrSpec> {
        RxbrW::new(self, 0)
    }
    #[doc = "Bit 1 - End Of Reception"]
    #[inline(always)]
    pub fn rxend(&mut self) -> RxendW<CecIsrSpec> {
        RxendW::new(self, 1)
    }
    #[doc = "Bit 2 - Rx-Overrun"]
    #[inline(always)]
    pub fn rxovr(&mut self) -> RxovrW<CecIsrSpec> {
        RxovrW::new(self, 2)
    }
    #[doc = "Bit 3 - Rx-Bit Rising Error"]
    #[inline(always)]
    pub fn bre(&mut self) -> BreW<CecIsrSpec> {
        BreW::new(self, 3)
    }
    #[doc = "Bit 4 - Rx-Short Bit Period Error"]
    #[inline(always)]
    pub fn sbpe(&mut self) -> SbpeW<CecIsrSpec> {
        SbpeW::new(self, 4)
    }
    #[doc = "Bit 5 - Rx-Long Bit Period Error"]
    #[inline(always)]
    pub fn lbpe(&mut self) -> LbpeW<CecIsrSpec> {
        LbpeW::new(self, 5)
    }
    #[doc = "Bit 6 - Rx-Missing Acknowledge"]
    #[inline(always)]
    pub fn rxacke(&mut self) -> RxackeW<CecIsrSpec> {
        RxackeW::new(self, 6)
    }
    #[doc = "Bit 7 - Arbitration Lost"]
    #[inline(always)]
    pub fn arblst(&mut self) -> ArblstW<CecIsrSpec> {
        ArblstW::new(self, 7)
    }
    #[doc = "Bit 8 - Tx-Byte Request"]
    #[inline(always)]
    pub fn txbr(&mut self) -> TxbrW<CecIsrSpec> {
        TxbrW::new(self, 8)
    }
    #[doc = "Bit 9 - End of Transmission"]
    #[inline(always)]
    pub fn txend(&mut self) -> TxendW<CecIsrSpec> {
        TxendW::new(self, 9)
    }
    #[doc = "Bit 10 - Tx-Buffer Underrun"]
    #[inline(always)]
    pub fn txudr(&mut self) -> TxudrW<CecIsrSpec> {
        TxudrW::new(self, 10)
    }
    #[doc = "Bit 11 - Tx-Error"]
    #[inline(always)]
    pub fn txerr(&mut self) -> TxerrW<CecIsrSpec> {
        TxerrW::new(self, 11)
    }
    #[doc = "Bit 12 - Tx-Missing Acknowledge Error"]
    #[inline(always)]
    pub fn txacke(&mut self) -> TxackeW<CecIsrSpec> {
        TxackeW::new(self, 12)
    }
}
#[doc = "CEC Interrupt and Status Register\n\nYou can [`read`](crate::Reg::read) this register and get [`cec_isr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cec_isr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CecIsrSpec;
impl crate::RegisterSpec for CecIsrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cec_isr::R`](R) reader structure"]
impl crate::Readable for CecIsrSpec {}
#[doc = "`write(|w| ..)` method takes [`cec_isr::W`](W) writer structure"]
impl crate::Writable for CecIsrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CEC_ISR to value 0"]
impl crate::Resettable for CecIsrSpec {}
