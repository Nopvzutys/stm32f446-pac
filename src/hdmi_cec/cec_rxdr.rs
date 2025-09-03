#[doc = "Register `CEC_RXDR` reader"]
pub type R = crate::R<CecRxdrSpec>;
#[doc = "Field `RXD` reader - Rx Data register"]
pub type RxdR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Rx Data register"]
    #[inline(always)]
    pub fn rxd(&self) -> RxdR {
        RxdR::new((self.bits & 0xff) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CEC_RXDR")
            .field("rxd", &self.rxd())
            .finish()
    }
}
#[doc = "CEC Rx Data Register\n\nYou can [`read`](crate::Reg::read) this register and get [`cec_rxdr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CecRxdrSpec;
impl crate::RegisterSpec for CecRxdrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cec_rxdr::R`](R) reader structure"]
impl crate::Readable for CecRxdrSpec {}
#[doc = "`reset()` method sets CEC_RXDR to value 0"]
impl crate::Resettable for CecRxdrSpec {}
