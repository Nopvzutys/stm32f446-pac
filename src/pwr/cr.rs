#[doc = "Register `CR` reader"]
pub type R = crate::R<CrSpec>;
#[doc = "Register `CR` writer"]
pub type W = crate::W<CrSpec>;
#[doc = "Field `LPDS` reader - Low-power deep sleep"]
pub type LpdsR = crate::BitReader;
#[doc = "Field `LPDS` writer - Low-power deep sleep"]
pub type LpdsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDDS` reader - Power down deepsleep"]
pub type PddsR = crate::BitReader;
#[doc = "Field `PDDS` writer - Power down deepsleep"]
pub type PddsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CWUF` reader - Clear wakeup flag"]
pub type CwufR = crate::BitReader;
#[doc = "Field `CWUF` writer - Clear wakeup flag"]
pub type CwufW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CSBF` reader - Clear standby flag"]
pub type CsbfR = crate::BitReader;
#[doc = "Field `CSBF` writer - Clear standby flag"]
pub type CsbfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PVDE` reader - Power voltage detector enable"]
pub type PvdeR = crate::BitReader;
#[doc = "Field `PVDE` writer - Power voltage detector enable"]
pub type PvdeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PLS` reader - PVD level selection"]
pub type PlsR = crate::FieldReader;
#[doc = "Field `PLS` writer - PVD level selection"]
pub type PlsW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `DBP` reader - Disable backup domain write protection"]
pub type DbpR = crate::BitReader;
#[doc = "Field `DBP` writer - Disable backup domain write protection"]
pub type DbpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FPDS` reader - Flash power down in Stop mode"]
pub type FpdsR = crate::BitReader;
#[doc = "Field `FPDS` writer - Flash power down in Stop mode"]
pub type FpdsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LPLVDS` reader - Low-Power Regulator Low Voltage in deepsleep"]
pub type LplvdsR = crate::BitReader;
#[doc = "Field `LPLVDS` writer - Low-Power Regulator Low Voltage in deepsleep"]
pub type LplvdsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MRLVDS` reader - Main regulator low voltage in deepsleep mode"]
pub type MrlvdsR = crate::BitReader;
#[doc = "Field `MRLVDS` writer - Main regulator low voltage in deepsleep mode"]
pub type MrlvdsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADCDC1` reader - ADCDC1"]
pub type Adcdc1R = crate::BitReader;
#[doc = "Field `ADCDC1` writer - ADCDC1"]
pub type Adcdc1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `VOS` reader - Regulator voltage scaling output selection"]
pub type VosR = crate::FieldReader;
#[doc = "Field `VOS` writer - Regulator voltage scaling output selection"]
pub type VosW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ODEN` reader - Over-drive enable"]
pub type OdenR = crate::BitReader;
#[doc = "Field `ODEN` writer - Over-drive enable"]
pub type OdenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ODSWEN` reader - Over-drive switching enabled"]
pub type OdswenR = crate::BitReader;
#[doc = "Field `ODSWEN` writer - Over-drive switching enabled"]
pub type OdswenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UDEN` reader - Under-drive enable in stop mode"]
pub type UdenR = crate::FieldReader;
#[doc = "Field `UDEN` writer - Under-drive enable in stop mode"]
pub type UdenW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `FMSSR` reader - Flash Memory Stop while System Run"]
pub type FmssrR = crate::BitReader;
#[doc = "Field `FMSSR` writer - Flash Memory Stop while System Run"]
pub type FmssrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FISSR` reader - Flash Interface Stop while System Run"]
pub type FissrR = crate::BitReader;
#[doc = "Field `FISSR` writer - Flash Interface Stop while System Run"]
pub type FissrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Low-power deep sleep"]
    #[inline(always)]
    pub fn lpds(&self) -> LpdsR {
        LpdsR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Power down deepsleep"]
    #[inline(always)]
    pub fn pdds(&self) -> PddsR {
        PddsR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Clear wakeup flag"]
    #[inline(always)]
    pub fn cwuf(&self) -> CwufR {
        CwufR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Clear standby flag"]
    #[inline(always)]
    pub fn csbf(&self) -> CsbfR {
        CsbfR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Power voltage detector enable"]
    #[inline(always)]
    pub fn pvde(&self) -> PvdeR {
        PvdeR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:7 - PVD level selection"]
    #[inline(always)]
    pub fn pls(&self) -> PlsR {
        PlsR::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bit 8 - Disable backup domain write protection"]
    #[inline(always)]
    pub fn dbp(&self) -> DbpR {
        DbpR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Flash power down in Stop mode"]
    #[inline(always)]
    pub fn fpds(&self) -> FpdsR {
        FpdsR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Low-Power Regulator Low Voltage in deepsleep"]
    #[inline(always)]
    pub fn lplvds(&self) -> LplvdsR {
        LplvdsR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Main regulator low voltage in deepsleep mode"]
    #[inline(always)]
    pub fn mrlvds(&self) -> MrlvdsR {
        MrlvdsR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 13 - ADCDC1"]
    #[inline(always)]
    pub fn adcdc1(&self) -> Adcdc1R {
        Adcdc1R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:15 - Regulator voltage scaling output selection"]
    #[inline(always)]
    pub fn vos(&self) -> VosR {
        VosR::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bit 16 - Over-drive enable"]
    #[inline(always)]
    pub fn oden(&self) -> OdenR {
        OdenR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Over-drive switching enabled"]
    #[inline(always)]
    pub fn odswen(&self) -> OdswenR {
        OdswenR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:19 - Under-drive enable in stop mode"]
    #[inline(always)]
    pub fn uden(&self) -> UdenR {
        UdenR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bit 20 - Flash Memory Stop while System Run"]
    #[inline(always)]
    pub fn fmssr(&self) -> FmssrR {
        FmssrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Flash Interface Stop while System Run"]
    #[inline(always)]
    pub fn fissr(&self) -> FissrR {
        FissrR::new(((self.bits >> 21) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CR")
            .field("lpds", &self.lpds())
            .field("pdds", &self.pdds())
            .field("cwuf", &self.cwuf())
            .field("csbf", &self.csbf())
            .field("pvde", &self.pvde())
            .field("pls", &self.pls())
            .field("dbp", &self.dbp())
            .field("fpds", &self.fpds())
            .field("lplvds", &self.lplvds())
            .field("mrlvds", &self.mrlvds())
            .field("adcdc1", &self.adcdc1())
            .field("vos", &self.vos())
            .field("oden", &self.oden())
            .field("odswen", &self.odswen())
            .field("uden", &self.uden())
            .field("fmssr", &self.fmssr())
            .field("fissr", &self.fissr())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Low-power deep sleep"]
    #[inline(always)]
    pub fn lpds(&mut self) -> LpdsW<CrSpec> {
        LpdsW::new(self, 0)
    }
    #[doc = "Bit 1 - Power down deepsleep"]
    #[inline(always)]
    pub fn pdds(&mut self) -> PddsW<CrSpec> {
        PddsW::new(self, 1)
    }
    #[doc = "Bit 2 - Clear wakeup flag"]
    #[inline(always)]
    pub fn cwuf(&mut self) -> CwufW<CrSpec> {
        CwufW::new(self, 2)
    }
    #[doc = "Bit 3 - Clear standby flag"]
    #[inline(always)]
    pub fn csbf(&mut self) -> CsbfW<CrSpec> {
        CsbfW::new(self, 3)
    }
    #[doc = "Bit 4 - Power voltage detector enable"]
    #[inline(always)]
    pub fn pvde(&mut self) -> PvdeW<CrSpec> {
        PvdeW::new(self, 4)
    }
    #[doc = "Bits 5:7 - PVD level selection"]
    #[inline(always)]
    pub fn pls(&mut self) -> PlsW<CrSpec> {
        PlsW::new(self, 5)
    }
    #[doc = "Bit 8 - Disable backup domain write protection"]
    #[inline(always)]
    pub fn dbp(&mut self) -> DbpW<CrSpec> {
        DbpW::new(self, 8)
    }
    #[doc = "Bit 9 - Flash power down in Stop mode"]
    #[inline(always)]
    pub fn fpds(&mut self) -> FpdsW<CrSpec> {
        FpdsW::new(self, 9)
    }
    #[doc = "Bit 10 - Low-Power Regulator Low Voltage in deepsleep"]
    #[inline(always)]
    pub fn lplvds(&mut self) -> LplvdsW<CrSpec> {
        LplvdsW::new(self, 10)
    }
    #[doc = "Bit 11 - Main regulator low voltage in deepsleep mode"]
    #[inline(always)]
    pub fn mrlvds(&mut self) -> MrlvdsW<CrSpec> {
        MrlvdsW::new(self, 11)
    }
    #[doc = "Bit 13 - ADCDC1"]
    #[inline(always)]
    pub fn adcdc1(&mut self) -> Adcdc1W<CrSpec> {
        Adcdc1W::new(self, 13)
    }
    #[doc = "Bits 14:15 - Regulator voltage scaling output selection"]
    #[inline(always)]
    pub fn vos(&mut self) -> VosW<CrSpec> {
        VosW::new(self, 14)
    }
    #[doc = "Bit 16 - Over-drive enable"]
    #[inline(always)]
    pub fn oden(&mut self) -> OdenW<CrSpec> {
        OdenW::new(self, 16)
    }
    #[doc = "Bit 17 - Over-drive switching enabled"]
    #[inline(always)]
    pub fn odswen(&mut self) -> OdswenW<CrSpec> {
        OdswenW::new(self, 17)
    }
    #[doc = "Bits 18:19 - Under-drive enable in stop mode"]
    #[inline(always)]
    pub fn uden(&mut self) -> UdenW<CrSpec> {
        UdenW::new(self, 18)
    }
    #[doc = "Bit 20 - Flash Memory Stop while System Run"]
    #[inline(always)]
    pub fn fmssr(&mut self) -> FmssrW<CrSpec> {
        FmssrW::new(self, 20)
    }
    #[doc = "Bit 21 - Flash Interface Stop while System Run"]
    #[inline(always)]
    pub fn fissr(&mut self) -> FissrW<CrSpec> {
        FissrW::new(self, 21)
    }
}
#[doc = "power control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CrSpec;
impl crate::RegisterSpec for CrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cr::R`](R) reader structure"]
impl crate::Readable for CrSpec {}
#[doc = "`write(|w| ..)` method takes [`cr::W`](W) writer structure"]
impl crate::Writable for CrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CR to value 0xc000"]
impl crate::Resettable for CrSpec {
    const RESET_VALUE: u32 = 0xc000;
}
