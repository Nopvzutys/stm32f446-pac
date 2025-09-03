#[doc = "Register `CEC_CR` reader"]
pub type R = crate::R<CecCrSpec>;
#[doc = "Register `CEC_CR` writer"]
pub type W = crate::W<CecCrSpec>;
#[doc = "Field `CECEN` reader - CEC Enable"]
pub type CecenR = crate::BitReader;
#[doc = "Field `CECEN` writer - CEC Enable"]
pub type CecenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXSOM` reader - Tx Start Of Message"]
pub type TxsomR = crate::BitReader;
#[doc = "Field `TXEOM` reader - Tx End Of Message"]
pub type TxeomR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - CEC Enable"]
    #[inline(always)]
    pub fn cecen(&self) -> CecenR {
        CecenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Tx Start Of Message"]
    #[inline(always)]
    pub fn txsom(&self) -> TxsomR {
        TxsomR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Tx End Of Message"]
    #[inline(always)]
    pub fn txeom(&self) -> TxeomR {
        TxeomR::new(((self.bits >> 2) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CEC_CR")
            .field("txeom", &self.txeom())
            .field("txsom", &self.txsom())
            .field("cecen", &self.cecen())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - CEC Enable"]
    #[inline(always)]
    pub fn cecen(&mut self) -> CecenW<CecCrSpec> {
        CecenW::new(self, 0)
    }
}
#[doc = "CEC control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cec_cr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cec_cr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CecCrSpec;
impl crate::RegisterSpec for CecCrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cec_cr::R`](R) reader structure"]
impl crate::Readable for CecCrSpec {}
#[doc = "`write(|w| ..)` method takes [`cec_cr::W`](W) writer structure"]
impl crate::Writable for CecCrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CEC_CR to value 0"]
impl crate::Resettable for CecCrSpec {}
