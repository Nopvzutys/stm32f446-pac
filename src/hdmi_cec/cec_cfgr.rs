#[doc = "Register `CEC_CFGR` reader"]
pub type R = crate::R<CecCfgrSpec>;
#[doc = "Register `CEC_CFGR` writer"]
pub type W = crate::W<CecCfgrSpec>;
#[doc = "Field `SFT` reader - Signal Free Time"]
pub type SftR = crate::FieldReader;
#[doc = "Field `SFT` writer - Signal Free Time"]
pub type SftW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `RXTOL` reader - Rx-Tolerance"]
pub type RxtolR = crate::BitReader;
#[doc = "Field `RXTOL` writer - Rx-Tolerance"]
pub type RxtolW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BRESTP` reader - Rx-Stop on Bit Rising Error"]
pub type BrestpR = crate::BitReader;
#[doc = "Field `BRESTP` writer - Rx-Stop on Bit Rising Error"]
pub type BrestpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BREGEN` reader - Generate Error-Bit on Bit Rising Error"]
pub type BregenR = crate::BitReader;
#[doc = "Field `BREGEN` writer - Generate Error-Bit on Bit Rising Error"]
pub type BregenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LBPEGEN` reader - Generate Error-Bit on Long Bit Period Error"]
pub type LbpegenR = crate::BitReader;
#[doc = "Field `LBPEGEN` writer - Generate Error-Bit on Long Bit Period Error"]
pub type LbpegenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BRDNOGEN` reader - Avoid Error-Bit Generation in Broadcast"]
pub type BrdnogenR = crate::BitReader;
#[doc = "Field `BRDNOGEN` writer - Avoid Error-Bit Generation in Broadcast"]
pub type BrdnogenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SFTOP` reader - SFT Option Bit"]
pub type SftopR = crate::BitReader;
#[doc = "Field `SFTOP` writer - SFT Option Bit"]
pub type SftopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OAR` reader - Own addresses configuration"]
pub type OarR = crate::FieldReader<u16>;
#[doc = "Field `OAR` writer - Own addresses configuration"]
pub type OarW<'a, REG> = crate::FieldWriter<'a, REG, 15, u16>;
#[doc = "Field `LSTN` reader - Listen mode"]
pub type LstnR = crate::BitReader;
#[doc = "Field `LSTN` writer - Listen mode"]
pub type LstnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2 - Signal Free Time"]
    #[inline(always)]
    pub fn sft(&self) -> SftR {
        SftR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - Rx-Tolerance"]
    #[inline(always)]
    pub fn rxtol(&self) -> RxtolR {
        RxtolR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Rx-Stop on Bit Rising Error"]
    #[inline(always)]
    pub fn brestp(&self) -> BrestpR {
        BrestpR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Generate Error-Bit on Bit Rising Error"]
    #[inline(always)]
    pub fn bregen(&self) -> BregenR {
        BregenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Generate Error-Bit on Long Bit Period Error"]
    #[inline(always)]
    pub fn lbpegen(&self) -> LbpegenR {
        LbpegenR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Avoid Error-Bit Generation in Broadcast"]
    #[inline(always)]
    pub fn brdnogen(&self) -> BrdnogenR {
        BrdnogenR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - SFT Option Bit"]
    #[inline(always)]
    pub fn sftop(&self) -> SftopR {
        SftopR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 16:30 - Own addresses configuration"]
    #[inline(always)]
    pub fn oar(&self) -> OarR {
        OarR::new(((self.bits >> 16) & 0x7fff) as u16)
    }
    #[doc = "Bit 31 - Listen mode"]
    #[inline(always)]
    pub fn lstn(&self) -> LstnR {
        LstnR::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CEC_CFGR")
            .field("lstn", &self.lstn())
            .field("oar", &self.oar())
            .field("sftop", &self.sftop())
            .field("brdnogen", &self.brdnogen())
            .field("lbpegen", &self.lbpegen())
            .field("bregen", &self.bregen())
            .field("brestp", &self.brestp())
            .field("rxtol", &self.rxtol())
            .field("sft", &self.sft())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:2 - Signal Free Time"]
    #[inline(always)]
    pub fn sft(&mut self) -> SftW<CecCfgrSpec> {
        SftW::new(self, 0)
    }
    #[doc = "Bit 3 - Rx-Tolerance"]
    #[inline(always)]
    pub fn rxtol(&mut self) -> RxtolW<CecCfgrSpec> {
        RxtolW::new(self, 3)
    }
    #[doc = "Bit 4 - Rx-Stop on Bit Rising Error"]
    #[inline(always)]
    pub fn brestp(&mut self) -> BrestpW<CecCfgrSpec> {
        BrestpW::new(self, 4)
    }
    #[doc = "Bit 5 - Generate Error-Bit on Bit Rising Error"]
    #[inline(always)]
    pub fn bregen(&mut self) -> BregenW<CecCfgrSpec> {
        BregenW::new(self, 5)
    }
    #[doc = "Bit 6 - Generate Error-Bit on Long Bit Period Error"]
    #[inline(always)]
    pub fn lbpegen(&mut self) -> LbpegenW<CecCfgrSpec> {
        LbpegenW::new(self, 6)
    }
    #[doc = "Bit 7 - Avoid Error-Bit Generation in Broadcast"]
    #[inline(always)]
    pub fn brdnogen(&mut self) -> BrdnogenW<CecCfgrSpec> {
        BrdnogenW::new(self, 7)
    }
    #[doc = "Bit 8 - SFT Option Bit"]
    #[inline(always)]
    pub fn sftop(&mut self) -> SftopW<CecCfgrSpec> {
        SftopW::new(self, 8)
    }
    #[doc = "Bits 16:30 - Own addresses configuration"]
    #[inline(always)]
    pub fn oar(&mut self) -> OarW<CecCfgrSpec> {
        OarW::new(self, 16)
    }
    #[doc = "Bit 31 - Listen mode"]
    #[inline(always)]
    pub fn lstn(&mut self) -> LstnW<CecCfgrSpec> {
        LstnW::new(self, 31)
    }
}
#[doc = "CEC configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`cec_cfgr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cec_cfgr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CecCfgrSpec;
impl crate::RegisterSpec for CecCfgrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cec_cfgr::R`](R) reader structure"]
impl crate::Readable for CecCfgrSpec {}
#[doc = "`write(|w| ..)` method takes [`cec_cfgr::W`](W) writer structure"]
impl crate::Writable for CecCfgrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CEC_CFGR to value 0"]
impl crate::Resettable for CecCfgrSpec {}
