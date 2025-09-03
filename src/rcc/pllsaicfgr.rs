#[doc = "Register `PLLSAICFGR` reader"]
pub type R = crate::R<PllsaicfgrSpec>;
#[doc = "Register `PLLSAICFGR` writer"]
pub type W = crate::W<PllsaicfgrSpec>;
#[doc = "Field `PLLSAIM` reader - Division factor for audio PLLSAI input clock"]
pub type PllsaimR = crate::FieldReader;
#[doc = "Field `PLLSAIM` writer - Division factor for audio PLLSAI input clock"]
pub type PllsaimW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `PLLSAIN` reader - PLLSAI division factor for VCO"]
pub type PllsainR = crate::FieldReader<u16>;
#[doc = "Field `PLLSAIN` writer - PLLSAI division factor for VCO"]
pub type PllsainW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `PLLSAIP` reader - PLLSAI division factor for 48 MHz clock"]
pub type PllsaipR = crate::FieldReader;
#[doc = "Field `PLLSAIP` writer - PLLSAI division factor for 48 MHz clock"]
pub type PllsaipW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `PLLSAIQ` reader - PLLSAI division factor for SAIs clock"]
pub type PllsaiqR = crate::FieldReader;
#[doc = "Field `PLLSAIQ` writer - PLLSAI division factor for SAIs clock"]
pub type PllsaiqW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:5 - Division factor for audio PLLSAI input clock"]
    #[inline(always)]
    pub fn pllsaim(&self) -> PllsaimR {
        PllsaimR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:14 - PLLSAI division factor for VCO"]
    #[inline(always)]
    pub fn pllsain(&self) -> PllsainR {
        PllsainR::new(((self.bits >> 6) & 0x01ff) as u16)
    }
    #[doc = "Bits 16:17 - PLLSAI division factor for 48 MHz clock"]
    #[inline(always)]
    pub fn pllsaip(&self) -> PllsaipR {
        PllsaipR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 24:27 - PLLSAI division factor for SAIs clock"]
    #[inline(always)]
    pub fn pllsaiq(&self) -> PllsaiqR {
        PllsaiqR::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PLLSAICFGR")
            .field("pllsaim", &self.pllsaim())
            .field("pllsain", &self.pllsain())
            .field("pllsaip", &self.pllsaip())
            .field("pllsaiq", &self.pllsaiq())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:5 - Division factor for audio PLLSAI input clock"]
    #[inline(always)]
    pub fn pllsaim(&mut self) -> PllsaimW<PllsaicfgrSpec> {
        PllsaimW::new(self, 0)
    }
    #[doc = "Bits 6:14 - PLLSAI division factor for VCO"]
    #[inline(always)]
    pub fn pllsain(&mut self) -> PllsainW<PllsaicfgrSpec> {
        PllsainW::new(self, 6)
    }
    #[doc = "Bits 16:17 - PLLSAI division factor for 48 MHz clock"]
    #[inline(always)]
    pub fn pllsaip(&mut self) -> PllsaipW<PllsaicfgrSpec> {
        PllsaipW::new(self, 16)
    }
    #[doc = "Bits 24:27 - PLLSAI division factor for SAIs clock"]
    #[inline(always)]
    pub fn pllsaiq(&mut self) -> PllsaiqW<PllsaicfgrSpec> {
        PllsaiqW::new(self, 24)
    }
}
#[doc = "PLL configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`pllsaicfgr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pllsaicfgr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PllsaicfgrSpec;
impl crate::RegisterSpec for PllsaicfgrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pllsaicfgr::R`](R) reader structure"]
impl crate::Readable for PllsaicfgrSpec {}
#[doc = "`write(|w| ..)` method takes [`pllsaicfgr::W`](W) writer structure"]
impl crate::Writable for PllsaicfgrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PLLSAICFGR to value 0x2400_3000"]
impl crate::Resettable for PllsaicfgrSpec {
    const RESET_VALUE: u32 = 0x2400_3000;
}
