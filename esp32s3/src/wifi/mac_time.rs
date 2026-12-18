#[doc = "Register `MAC_TIME` reader"]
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
#[doc = "`MAC_TIME` register"]
pub struct MAC_TIME_SPEC;
unsafe impl crate::RegisterSpec for MAC_TIME_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
