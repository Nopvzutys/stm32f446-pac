#[doc = "Register `CMPCR` reader"]
pub type R = crate::R<CmpcrSpec>;
#[doc = "Field `CMP_PD` reader - Compensation cell power-down"]
pub type CmpPdR = crate::BitReader;
#[doc = "Field `READY` reader - READY"]
pub type ReadyR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Compensation cell power-down"]
    #[inline(always)]
    pub fn cmp_pd(&self) -> CmpPdR {
        CmpPdR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - READY"]
    #[inline(always)]
    pub fn ready(&self) -> ReadyR {
        ReadyR::new(((self.bits >> 8) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CMPCR")
            .field("ready", &self.ready())
            .field("cmp_pd", &self.cmp_pd())
            .finish()
    }
}
#[doc = "Compensation cell control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cmpcr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmpcrSpec;
impl crate::RegisterSpec for CmpcrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cmpcr::R`](R) reader structure"]
impl crate::Readable for CmpcrSpec {}
#[doc = "`reset()` method sets CMPCR to value 0"]
impl crate::Resettable for CmpcrSpec {}
