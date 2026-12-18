#[doc = "Register `PWR_INT_STATUS` reader"]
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
#[doc = "`PWR_INT_STATUS` register"]
pub struct PWR_INT_STATUS_SPEC;
unsafe impl crate::RegisterSpec for PWR_INT_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
