#[doc = "Register `OTG_HS_HFIR` reader"]
pub type R = crate::R<OtgHsHfirSpec>;
#[doc = "Register `OTG_HS_HFIR` writer"]
pub type W = crate::W<OtgHsHfirSpec>;
#[doc = "Field `FRIVL` reader - Frame interval"]
pub type FrivlR = crate::FieldReader<u16>;
#[doc = "Field `FRIVL` writer - Frame interval"]
pub type FrivlW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `RLDCTRL` reader - Reload control"]
pub type RldctrlR = crate::BitReader;
#[doc = "Field `RLDCTRL` writer - Reload control"]
pub type RldctrlW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:15 - Frame interval"]
    #[inline(always)]
    pub fn frivl(&self) -> FrivlR {
        FrivlR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - Reload control"]
    #[inline(always)]
    pub fn rldctrl(&self) -> RldctrlR {
        RldctrlR::new(((self.bits >> 16) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OTG_HS_HFIR")
            .field("frivl", &self.frivl())
            .field("rldctrl", &self.rldctrl())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - Frame interval"]
    #[inline(always)]
    pub fn frivl(&mut self) -> FrivlW<OtgHsHfirSpec> {
        FrivlW::new(self, 0)
    }
    #[doc = "Bit 16 - Reload control"]
    #[inline(always)]
    pub fn rldctrl(&mut self) -> RldctrlW<OtgHsHfirSpec> {
        RldctrlW::new(self, 16)
    }
}
#[doc = "OTG_HS Host frame interval register\n\nYou can [`read`](crate::Reg::read) this register and get [`otg_hs_hfir::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`otg_hs_hfir::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OtgHsHfirSpec;
impl crate::RegisterSpec for OtgHsHfirSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`otg_hs_hfir::R`](R) reader structure"]
impl crate::Readable for OtgHsHfirSpec {}
#[doc = "`write(|w| ..)` method takes [`otg_hs_hfir::W`](W) writer structure"]
impl crate::Writable for OtgHsHfirSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets OTG_HS_HFIR to value 0xea60"]
impl crate::Resettable for OtgHsHfirSpec {
    const RESET_VALUE: u32 = 0xea60;
}
