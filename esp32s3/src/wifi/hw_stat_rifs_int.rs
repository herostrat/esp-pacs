#[doc = "Register `HW_STAT_RIFS_INT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
}
#[doc = "`HW_STAT_RIFS_INT` register"]
pub struct HW_STAT_RIFS_INT_SPEC;
unsafe impl crate::RegisterSpec for HW_STAT_RIFS_INT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
