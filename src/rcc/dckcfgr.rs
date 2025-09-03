#[doc = "Register `DCKCFGR` reader"]
pub type R = crate::R<DckcfgrSpec>;
#[doc = "Register `DCKCFGR` writer"]
pub type W = crate::W<DckcfgrSpec>;
#[doc = "Field `PLLI2SDIVQ` reader - PLLI2S division factor for SAIs clock"]
pub type Plli2sdivqR = crate::FieldReader;
#[doc = "Field `PLLI2SDIVQ` writer - PLLI2S division factor for SAIs clock"]
pub type Plli2sdivqW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `PLLSAIDIVQ` reader - PLLSAI division factor for SAIs clock"]
pub type PllsaidivqR = crate::FieldReader;
#[doc = "Field `PLLSAIDIVQ` writer - PLLSAI division factor for SAIs clock"]
pub type PllsaidivqW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `SAI1SRC` reader - SAI1 clock source selection"]
pub type Sai1srcR = crate::FieldReader;
#[doc = "Field `SAI1SRC` writer - SAI1 clock source selection"]
pub type Sai1srcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `SAI2SRC` reader - SAI2 clock source selection"]
pub type Sai2srcR = crate::FieldReader;
#[doc = "Field `SAI2SRC` writer - SAI2 clock source selection"]
pub type Sai2srcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `TIMPRE` reader - Timers clocks prescalers selection"]
pub type TimpreR = crate::BitReader;
#[doc = "Field `TIMPRE` writer - Timers clocks prescalers selection"]
pub type TimpreW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `I2S1SRC` reader - I2S APB1 clock source selection"]
pub type I2s1srcR = crate::FieldReader;
#[doc = "Field `I2S1SRC` writer - I2S APB1 clock source selection"]
pub type I2s1srcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `I2S2SRC` reader - I2S APB2 clock source selection"]
pub type I2s2srcR = crate::FieldReader;
#[doc = "Field `I2S2SRC` writer - I2S APB2 clock source selection"]
pub type I2s2srcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:4 - PLLI2S division factor for SAIs clock"]
    #[inline(always)]
    pub fn plli2sdivq(&self) -> Plli2sdivqR {
        Plli2sdivqR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 8:12 - PLLSAI division factor for SAIs clock"]
    #[inline(always)]
    pub fn pllsaidivq(&self) -> PllsaidivqR {
        PllsaidivqR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 20:21 - SAI1 clock source selection"]
    #[inline(always)]
    pub fn sai1src(&self) -> Sai1srcR {
        Sai1srcR::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - SAI2 clock source selection"]
    #[inline(always)]
    pub fn sai2src(&self) -> Sai2srcR {
        Sai2srcR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24 - Timers clocks prescalers selection"]
    #[inline(always)]
    pub fn timpre(&self) -> TimpreR {
        TimpreR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - I2S APB1 clock source selection"]
    #[inline(always)]
    pub fn i2s1src(&self) -> I2s1srcR {
        I2s1srcR::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bits 27:28 - I2S APB2 clock source selection"]
    #[inline(always)]
    pub fn i2s2src(&self) -> I2s2srcR {
        I2s2srcR::new(((self.bits >> 27) & 3) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DCKCFGR")
            .field("plli2sdivq", &self.plli2sdivq())
            .field("pllsaidivq", &self.pllsaidivq())
            .field("sai1src", &self.sai1src())
            .field("sai2src", &self.sai2src())
            .field("timpre", &self.timpre())
            .field("i2s1src", &self.i2s1src())
            .field("i2s2src", &self.i2s2src())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:4 - PLLI2S division factor for SAIs clock"]
    #[inline(always)]
    pub fn plli2sdivq(&mut self) -> Plli2sdivqW<DckcfgrSpec> {
        Plli2sdivqW::new(self, 0)
    }
    #[doc = "Bits 8:12 - PLLSAI division factor for SAIs clock"]
    #[inline(always)]
    pub fn pllsaidivq(&mut self) -> PllsaidivqW<DckcfgrSpec> {
        PllsaidivqW::new(self, 8)
    }
    #[doc = "Bits 20:21 - SAI1 clock source selection"]
    #[inline(always)]
    pub fn sai1src(&mut self) -> Sai1srcW<DckcfgrSpec> {
        Sai1srcW::new(self, 20)
    }
    #[doc = "Bits 22:23 - SAI2 clock source selection"]
    #[inline(always)]
    pub fn sai2src(&mut self) -> Sai2srcW<DckcfgrSpec> {
        Sai2srcW::new(self, 22)
    }
    #[doc = "Bit 24 - Timers clocks prescalers selection"]
    #[inline(always)]
    pub fn timpre(&mut self) -> TimpreW<DckcfgrSpec> {
        TimpreW::new(self, 24)
    }
    #[doc = "Bits 25:26 - I2S APB1 clock source selection"]
    #[inline(always)]
    pub fn i2s1src(&mut self) -> I2s1srcW<DckcfgrSpec> {
        I2s1srcW::new(self, 25)
    }
    #[doc = "Bits 27:28 - I2S APB2 clock source selection"]
    #[inline(always)]
    pub fn i2s2src(&mut self) -> I2s2srcW<DckcfgrSpec> {
        I2s2srcW::new(self, 27)
    }
}
#[doc = "Dedicated Clock Configuration Register\n\nYou can [`read`](crate::Reg::read) this register and get [`dckcfgr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dckcfgr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DckcfgrSpec;
impl crate::RegisterSpec for DckcfgrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dckcfgr::R`](R) reader structure"]
impl crate::Readable for DckcfgrSpec {}
#[doc = "`write(|w| ..)` method takes [`dckcfgr::W`](W) writer structure"]
impl crate::Writable for DckcfgrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DCKCFGR to value 0"]
impl crate::Resettable for DckcfgrSpec {}
