#[doc = "Register `PLCP1_EXT%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PLCP1_EXT%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 19 - Bit 19 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn txq_bit_19(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 19 - Bit 19 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn txq_bit_19(&mut self) -> crate::BitWriter<'_, PLCP1_EXT_SPEC> {
        <crate::BitWriter<'_, PLCP1_EXT_SPEC>>::new(self, 19)
    }
}
#[doc = "`PLCP1_EXT%s` register"]
pub struct PLCP1_EXT_SPEC;
unsafe impl crate::RegisterSpec for PLCP1_EXT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
