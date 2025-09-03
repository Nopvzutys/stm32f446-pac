#[doc = "Register `DCKCFGR2` reader"]
pub type R = crate::R<Dckcfgr2Spec>;
#[doc = "Register `DCKCFGR2` writer"]
pub type W = crate::W<Dckcfgr2Spec>;
#[doc = "Field `FMPI2C1SEL` reader - I2C4 kernel clock source selection"]
pub type Fmpi2c1selR = crate::FieldReader;
#[doc = "Field `FMPI2C1SEL` writer - I2C4 kernel clock source selection"]
pub type Fmpi2c1selW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CECSEL` reader - HDMI CEC clock source selection"]
pub type CecselR = crate::BitReader;
#[doc = "Field `CECSEL` writer - HDMI CEC clock source selection"]
pub type CecselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CK48MSEL` reader - SDIO/USBFS/HS clock selection"]
pub type Ck48mselR = crate::BitReader;
#[doc = "Field `CK48MSEL` writer - SDIO/USBFS/HS clock selection"]
pub type Ck48mselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SDIOSEL` reader - SDIO clock selection"]
pub type SdioselR = crate::BitReader;
#[doc = "Field `SDIOSEL` writer - SDIO clock selection"]
pub type SdioselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPDIFSEL` reader - SPDIF clock selection"]
pub type SpdifselR = crate::BitReader;
#[doc = "Field `SPDIFSEL` writer - SPDIF clock selection"]
pub type SpdifselW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 22:23 - I2C4 kernel clock source selection"]
    #[inline(always)]
    pub fn fmpi2c1sel(&self) -> Fmpi2c1selR {
        Fmpi2c1selR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 26 - HDMI CEC clock source selection"]
    #[inline(always)]
    pub fn cecsel(&self) -> CecselR {
        CecselR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - SDIO/USBFS/HS clock selection"]
    #[inline(always)]
    pub fn ck48msel(&self) -> Ck48mselR {
        Ck48mselR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - SDIO clock selection"]
    #[inline(always)]
    pub fn sdiosel(&self) -> SdioselR {
        SdioselR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - SPDIF clock selection"]
    #[inline(always)]
    pub fn spdifsel(&self) -> SpdifselR {
        SpdifselR::new(((self.bits >> 29) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DCKCFGR2")
            .field("fmpi2c1sel", &self.fmpi2c1sel())
            .field("cecsel", &self.cecsel())
            .field("ck48msel", &self.ck48msel())
            .field("sdiosel", &self.sdiosel())
            .field("spdifsel", &self.spdifsel())
            .finish()
    }
}
impl W {
    #[doc = "Bits 22:23 - I2C4 kernel clock source selection"]
    #[inline(always)]
    pub fn fmpi2c1sel(&mut self) -> Fmpi2c1selW<Dckcfgr2Spec> {
        Fmpi2c1selW::new(self, 22)
    }
    #[doc = "Bit 26 - HDMI CEC clock source selection"]
    #[inline(always)]
    pub fn cecsel(&mut self) -> CecselW<Dckcfgr2Spec> {
        CecselW::new(self, 26)
    }
    #[doc = "Bit 27 - SDIO/USBFS/HS clock selection"]
    #[inline(always)]
    pub fn ck48msel(&mut self) -> Ck48mselW<Dckcfgr2Spec> {
        Ck48mselW::new(self, 27)
    }
    #[doc = "Bit 28 - SDIO clock selection"]
    #[inline(always)]
    pub fn sdiosel(&mut self) -> SdioselW<Dckcfgr2Spec> {
        SdioselW::new(self, 28)
    }
    #[doc = "Bit 29 - SPDIF clock selection"]
    #[inline(always)]
    pub fn spdifsel(&mut self) -> SpdifselW<Dckcfgr2Spec> {
        SpdifselW::new(self, 29)
    }
}
#[doc = "dedicated clocks configuration register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`dckcfgr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dckcfgr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dckcfgr2Spec;
impl crate::RegisterSpec for Dckcfgr2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dckcfgr2::R`](R) reader structure"]
impl crate::Readable for Dckcfgr2Spec {}
#[doc = "`write(|w| ..)` method takes [`dckcfgr2::W`](W) writer structure"]
impl crate::Writable for Dckcfgr2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DCKCFGR2 to value 0"]
impl crate::Resettable for Dckcfgr2Spec {}
