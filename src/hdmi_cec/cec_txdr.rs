#[doc = "Register `CEC_TXDR` writer"]
pub type W = crate::W<CecTxdrSpec>;
#[doc = "Field `TXD` writer - Tx Data register"]
pub type TxdW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[cfg(feature = "debug")]
impl core::fmt::Debug for crate::generic::Reg<CecTxdrSpec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bits 0:7 - Tx Data register"]
    #[inline(always)]
    pub fn txd(&mut self) -> TxdW<CecTxdrSpec> {
        TxdW::new(self, 0)
    }
}
#[doc = "CEC Tx data register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cec_txdr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CecTxdrSpec;
impl crate::RegisterSpec for CecTxdrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`cec_txdr::W`](W) writer structure"]
impl crate::Writable for CecTxdrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CEC_TXDR to value 0"]
impl crate::Resettable for CecTxdrSpec {}
