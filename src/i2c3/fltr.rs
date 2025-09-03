#[doc = "Register `FLTR` reader"]
pub type R = crate::R<FltrSpec>;
#[doc = "Register `FLTR` writer"]
pub type W = crate::W<FltrSpec>;
#[doc = "Field `DNF` reader - Digital noise filter"]
pub type DnfR = crate::FieldReader;
#[doc = "Field `DNF` writer - Digital noise filter"]
pub type DnfW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `ANOFF` reader - Analog noise filter OFF"]
pub type AnoffR = crate::BitReader;
#[doc = "Field `ANOFF` writer - Analog noise filter OFF"]
pub type AnoffW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3 - Digital noise filter"]
    #[inline(always)]
    pub fn dnf(&self) -> DnfR {
        DnfR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 4 - Analog noise filter OFF"]
    #[inline(always)]
    pub fn anoff(&self) -> AnoffR {
        AnoffR::new(((self.bits >> 4) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FLTR")
            .field("dnf", &self.dnf())
            .field("anoff", &self.anoff())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:3 - Digital noise filter"]
    #[inline(always)]
    pub fn dnf(&mut self) -> DnfW<FltrSpec> {
        DnfW::new(self, 0)
    }
    #[doc = "Bit 4 - Analog noise filter OFF"]
    #[inline(always)]
    pub fn anoff(&mut self) -> AnoffW<FltrSpec> {
        AnoffW::new(self, 4)
    }
}
#[doc = "I2C FLTR register\n\nYou can [`read`](crate::Reg::read) this register and get [`fltr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fltr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FltrSpec;
impl crate::RegisterSpec for FltrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fltr::R`](R) reader structure"]
impl crate::Readable for FltrSpec {}
#[doc = "`write(|w| ..)` method takes [`fltr::W`](W) writer structure"]
impl crate::Writable for FltrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLTR to value 0"]
impl crate::Resettable for FltrSpec {}
