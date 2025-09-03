#[doc = "Register `MEMRM` reader"]
pub type R = crate::R<MemrmSpec>;
#[doc = "Register `MEMRM` writer"]
pub type W = crate::W<MemrmSpec>;
#[doc = "Field `MEM_MODE` reader - Memory mapping selection"]
pub type MemModeR = crate::FieldReader;
#[doc = "Field `MEM_MODE` writer - Memory mapping selection"]
pub type MemModeW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `FB_MODE` reader - Flash bank mode selection"]
pub type FbModeR = crate::BitReader;
#[doc = "Field `FB_MODE` writer - Flash bank mode selection"]
pub type FbModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWP_FMC` reader - FMC memory mapping swap"]
pub type SwpFmcR = crate::FieldReader;
#[doc = "Field `SWP_FMC` writer - FMC memory mapping swap"]
pub type SwpFmcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:2 - Memory mapping selection"]
    #[inline(always)]
    pub fn mem_mode(&self) -> MemModeR {
        MemModeR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 8 - Flash bank mode selection"]
    #[inline(always)]
    pub fn fb_mode(&self) -> FbModeR {
        FbModeR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 10:11 - FMC memory mapping swap"]
    #[inline(always)]
    pub fn swp_fmc(&self) -> SwpFmcR {
        SwpFmcR::new(((self.bits >> 10) & 3) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MEMRM")
            .field("mem_mode", &self.mem_mode())
            .field("fb_mode", &self.fb_mode())
            .field("swp_fmc", &self.swp_fmc())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:2 - Memory mapping selection"]
    #[inline(always)]
    pub fn mem_mode(&mut self) -> MemModeW<MemrmSpec> {
        MemModeW::new(self, 0)
    }
    #[doc = "Bit 8 - Flash bank mode selection"]
    #[inline(always)]
    pub fn fb_mode(&mut self) -> FbModeW<MemrmSpec> {
        FbModeW::new(self, 8)
    }
    #[doc = "Bits 10:11 - FMC memory mapping swap"]
    #[inline(always)]
    pub fn swp_fmc(&mut self) -> SwpFmcW<MemrmSpec> {
        SwpFmcW::new(self, 10)
    }
}
#[doc = "memory remap register\n\nYou can [`read`](crate::Reg::read) this register and get [`memrm::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`memrm::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MemrmSpec;
impl crate::RegisterSpec for MemrmSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`memrm::R`](R) reader structure"]
impl crate::Readable for MemrmSpec {}
#[doc = "`write(|w| ..)` method takes [`memrm::W`](W) writer structure"]
impl crate::Writable for MemrmSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MEMRM to value 0"]
impl crate::Resettable for MemrmSpec {}
