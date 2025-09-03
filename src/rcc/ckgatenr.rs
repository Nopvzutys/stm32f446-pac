#[doc = "Register `CKGATENR` reader"]
pub type R = crate::R<CkgatenrSpec>;
#[doc = "Register `CKGATENR` writer"]
pub type W = crate::W<CkgatenrSpec>;
#[doc = "Field `AHB2APB1_CKEN` reader - AHB to APB1 Bridge clock enable"]
pub type Ahb2apb1CkenR = crate::BitReader;
#[doc = "Field `AHB2APB1_CKEN` writer - AHB to APB1 Bridge clock enable"]
pub type Ahb2apb1CkenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AHB2APB2_CKEN` reader - AHB to APB2 Bridge clock enable"]
pub type Ahb2apb2CkenR = crate::BitReader;
#[doc = "Field `AHB2APB2_CKEN` writer - AHB to APB2 Bridge clock enable"]
pub type Ahb2apb2CkenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CM4DBG_CKEN` reader - Cortex M4 ETM clock enable"]
pub type Cm4dbgCkenR = crate::BitReader;
#[doc = "Field `CM4DBG_CKEN` writer - Cortex M4 ETM clock enable"]
pub type Cm4dbgCkenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPARE_CKEN` reader - Spare clock enable"]
pub type SpareCkenR = crate::BitReader;
#[doc = "Field `SPARE_CKEN` writer - Spare clock enable"]
pub type SpareCkenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SRAM_CKEN` reader - SRQAM controller clock enable"]
pub type SramCkenR = crate::BitReader;
#[doc = "Field `SRAM_CKEN` writer - SRQAM controller clock enable"]
pub type SramCkenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLITF_CKEN` reader - Flash Interface clock enable"]
pub type FlitfCkenR = crate::BitReader;
#[doc = "Field `FLITF_CKEN` writer - Flash Interface clock enable"]
pub type FlitfCkenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RCC_CKEN` reader - RCC clock enable"]
pub type RccCkenR = crate::BitReader;
#[doc = "Field `RCC_CKEN` writer - RCC clock enable"]
pub type RccCkenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - AHB to APB1 Bridge clock enable"]
    #[inline(always)]
    pub fn ahb2apb1_cken(&self) -> Ahb2apb1CkenR {
        Ahb2apb1CkenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - AHB to APB2 Bridge clock enable"]
    #[inline(always)]
    pub fn ahb2apb2_cken(&self) -> Ahb2apb2CkenR {
        Ahb2apb2CkenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Cortex M4 ETM clock enable"]
    #[inline(always)]
    pub fn cm4dbg_cken(&self) -> Cm4dbgCkenR {
        Cm4dbgCkenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Spare clock enable"]
    #[inline(always)]
    pub fn spare_cken(&self) -> SpareCkenR {
        SpareCkenR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - SRQAM controller clock enable"]
    #[inline(always)]
    pub fn sram_cken(&self) -> SramCkenR {
        SramCkenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Flash Interface clock enable"]
    #[inline(always)]
    pub fn flitf_cken(&self) -> FlitfCkenR {
        FlitfCkenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - RCC clock enable"]
    #[inline(always)]
    pub fn rcc_cken(&self) -> RccCkenR {
        RccCkenR::new(((self.bits >> 6) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CKGATENR")
            .field("ahb2apb1_cken", &self.ahb2apb1_cken())
            .field("ahb2apb2_cken", &self.ahb2apb2_cken())
            .field("cm4dbg_cken", &self.cm4dbg_cken())
            .field("spare_cken", &self.spare_cken())
            .field("sram_cken", &self.sram_cken())
            .field("flitf_cken", &self.flitf_cken())
            .field("rcc_cken", &self.rcc_cken())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - AHB to APB1 Bridge clock enable"]
    #[inline(always)]
    pub fn ahb2apb1_cken(&mut self) -> Ahb2apb1CkenW<CkgatenrSpec> {
        Ahb2apb1CkenW::new(self, 0)
    }
    #[doc = "Bit 1 - AHB to APB2 Bridge clock enable"]
    #[inline(always)]
    pub fn ahb2apb2_cken(&mut self) -> Ahb2apb2CkenW<CkgatenrSpec> {
        Ahb2apb2CkenW::new(self, 1)
    }
    #[doc = "Bit 2 - Cortex M4 ETM clock enable"]
    #[inline(always)]
    pub fn cm4dbg_cken(&mut self) -> Cm4dbgCkenW<CkgatenrSpec> {
        Cm4dbgCkenW::new(self, 2)
    }
    #[doc = "Bit 3 - Spare clock enable"]
    #[inline(always)]
    pub fn spare_cken(&mut self) -> SpareCkenW<CkgatenrSpec> {
        SpareCkenW::new(self, 3)
    }
    #[doc = "Bit 4 - SRQAM controller clock enable"]
    #[inline(always)]
    pub fn sram_cken(&mut self) -> SramCkenW<CkgatenrSpec> {
        SramCkenW::new(self, 4)
    }
    #[doc = "Bit 5 - Flash Interface clock enable"]
    #[inline(always)]
    pub fn flitf_cken(&mut self) -> FlitfCkenW<CkgatenrSpec> {
        FlitfCkenW::new(self, 5)
    }
    #[doc = "Bit 6 - RCC clock enable"]
    #[inline(always)]
    pub fn rcc_cken(&mut self) -> RccCkenW<CkgatenrSpec> {
        RccCkenW::new(self, 6)
    }
}
#[doc = "clocks gated enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`ckgatenr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ckgatenr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CkgatenrSpec;
impl crate::RegisterSpec for CkgatenrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ckgatenr::R`](R) reader structure"]
impl crate::Readable for CkgatenrSpec {}
#[doc = "`write(|w| ..)` method takes [`ckgatenr::W`](W) writer structure"]
impl crate::Writable for CkgatenrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CKGATENR to value 0"]
impl crate::Resettable for CkgatenrSpec {}
