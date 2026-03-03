#![cfg_attr(not(any(test, feature = "export-abi")), no_main)]
#![cfg_attr(not(any(test, feature = "export-abi")), no_std)]
#[macro_use]
extern crate alloc;

use alloc::vec::Vec;
use stylus_sdk::{
    alloy_primitives::{Address, B256, Uint},
    alloy_sol_types::{sol, SolError},
    prelude::*,
};

sol! {
    event InstitutionApprovalUpdated(address indexed institution, bool approved);
    event CredentialRevoked(bytes32 indexed credentialHash, uint40 revokedAt, address indexed revokedBy);
}

sol! {
    error NotAdmin();
    error NotAuthorizedInstitution();
    error ZeroAddressInstitution();
    error ZeroCredentialHash();
    error AlreadyRevoked();
    error TimestampOverflow();
}

sol_storage! {
    #[entrypoint]
    pub struct CredentialRevocationRegistry {
        address admin;
        mapping(bytes32 => uint40) revoked_at;
        mapping(address => bool) approved;
    }
}

fn ensure_admin(caller: Address, admin: Address) -> Result<(), Vec<u8>> {
    if caller != admin {
        return Err(NotAdmin {}.abi_encode());
    }
    Ok(())
}

fn ensure_revoker(caller: Address, admin: Address, institution_approved: bool) -> Result<(), Vec<u8>> {
    if caller != admin && !institution_approved {
        return Err(NotAuthorizedInstitution {}.abi_encode());
    }
    Ok(())
}

fn ensure_non_zero_credential(hash: B256) -> Result<(), Vec<u8>> {
    if hash == B256::ZERO {
        return Err(ZeroCredentialHash {}.abi_encode());
    }
    Ok(())
}

#[public]
impl CredentialRevocationRegistry {
    /// One-time admin initialization. If already initialized, keeps existing admin.
    pub fn initialize(&mut self) {
        if self.admin.get() == Address::ZERO {
            self.admin.set(self.vm().msg_sender());
        }
    }

    pub fn admin(&self) -> Address {
        self.admin.get()
    }

    pub fn approve_institution(&mut self, institution: Address, status: bool) -> Result<(), Vec<u8>> {
        ensure_admin(self.vm().msg_sender(), self.admin.get())?;
        if institution == Address::ZERO {
            return Err(ZeroAddressInstitution {}.abi_encode());
        }
        self.approved.setter(institution).set(status);
        self.vm().log(InstitutionApprovalUpdated {
            institution,
            approved: status,
        });
        Ok(())
    }

    pub fn revoke_credential(&mut self, credential_hash: B256) -> Result<(), Vec<u8>> {
        ensure_non_zero_credential(credential_hash)?;
        let caller = self.vm().msg_sender();
        ensure_revoker(caller, self.admin.get(), self.approved.get(caller))?;

        if self.revoked_at.get(credential_hash) != Uint::<40, 1>::ZERO {
            return Err(AlreadyRevoked {}.abi_encode());
        }

        let timestamp = self.vm().block_timestamp();
        let revoked_at_u40 = u64::try_from(timestamp).map_err(|_| TimestampOverflow {}.abi_encode())?;
        if revoked_at_u40 > ((1u64 << 40) - 1) {
            return Err(TimestampOverflow {}.abi_encode());
        }

        let revoked_at_value = Uint::<40, 1>::from(revoked_at_u40);
        self.revoked_at.setter(credential_hash).set(revoked_at_value);
        self.vm().log(CredentialRevoked {
            credentialHash: credential_hash,
            revokedAt: revoked_at_value,
            revokedBy: caller,
        });
        Ok(())
    }

    pub fn is_revoked(&self, credential_hash: B256) -> bool {
        self.revoked_at.get(credential_hash) != Uint::<40, 1>::ZERO
    }

    pub fn revoked_at(&self, credential_hash: B256) -> u64 {
        self.revoked_at.get(credential_hash).to::<u64>()
    }

    pub fn is_institution_approved(&self, institution: Address) -> bool {
        self.approved.get(institution)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::collections::BTreeMap;

    #[derive(Default)]
    struct RegistryState {
        admin: Address,
        approved: BTreeMap<Address, bool>,
        revoked_at: BTreeMap<B256, u64>,
    }

    impl RegistryState {
        fn approve_institution(
            &mut self,
            caller: Address,
            institution: Address,
            status: bool,
        ) -> Result<(), Vec<u8>> {
            ensure_admin(caller, self.admin)?;
            if institution == Address::ZERO {
                return Err(ZeroAddressInstitution {}.abi_encode());
            }
            self.approved.insert(institution, status);
            Ok(())
        }

        fn revoke_credential(
            &mut self,
            caller: Address,
            credential_hash: B256,
            now: u64,
        ) -> Result<(), Vec<u8>> {
            ensure_non_zero_credential(credential_hash)?;
            ensure_revoker(caller, self.admin, *self.approved.get(&caller).unwrap_or(&false))?;
            if self.revoked_at.contains_key(&credential_hash) {
                return Err(AlreadyRevoked {}.abi_encode());
            }
            if now > ((1u64 << 40) - 1) {
                return Err(TimestampOverflow {}.abi_encode());
            }
            self.revoked_at.insert(credential_hash, now);
            Ok(())
        }

        fn is_revoked(&self, credential_hash: B256) -> bool {
            self.revoked_at.contains_key(&credential_hash)
        }
    }

    fn addr(n: u64) -> Address {
        Address::from([n as u8; 20])
    }

    fn hash(n: u64) -> B256 {
        B256::from([n as u8; 32])
    }

    #[test]
    fn admin_can_approve_and_unapprove_institution() {
        let mut state = RegistryState { admin: addr(1), ..Default::default() };
        let institution = addr(2);
        state.approve_institution(addr(1), institution, true).unwrap();
        assert_eq!(state.approved.get(&institution), Some(&true));
        state.approve_institution(addr(1), institution, false).unwrap();
        assert_eq!(state.approved.get(&institution), Some(&false));
    }

    #[test]
    fn non_admin_cannot_approve_institution() {
        let mut state = RegistryState { admin: addr(1), ..Default::default() };
        let err = state.approve_institution(addr(9), addr(2), true).unwrap_err();
        assert_eq!(err, NotAdmin {}.abi_encode());
    }

    #[test]
    fn cannot_approve_zero_address_institution() {
        let mut state = RegistryState { admin: addr(1), ..Default::default() };
        let err = state.approve_institution(addr(1), Address::ZERO, true).unwrap_err();
        assert_eq!(err, ZeroAddressInstitution {}.abi_encode());
    }

    #[test]
    fn approved_institution_can_revoke() {
        let mut state = RegistryState { admin: addr(1), ..Default::default() };
        let institution = addr(2);
        let credential = hash(7);
        state.approve_institution(addr(1), institution, true).unwrap();
        state.revoke_credential(institution, credential, 1_700_000_000).unwrap();
        assert!(state.is_revoked(credential));
    }

    #[test]
    fn admin_can_revoke_without_approval() {
        let mut state = RegistryState { admin: addr(1), ..Default::default() };
        let credential = hash(10);
        state.revoke_credential(addr(1), credential, 1_700_000_123).unwrap();
        assert!(state.is_revoked(credential));
    }

    #[test]
    fn unapproved_institution_cannot_revoke() {
        let mut state = RegistryState { admin: addr(1), ..Default::default() };
        let err = state.revoke_credential(addr(3), hash(5), 1_700_000_001).unwrap_err();
        assert_eq!(err, NotAuthorizedInstitution {}.abi_encode());
    }

    #[test]
    fn cannot_revoke_zero_hash() {
        let mut state = RegistryState { admin: addr(1), ..Default::default() };
        let err = state.revoke_credential(addr(1), B256::ZERO, 1_700_000_001).unwrap_err();
        assert_eq!(err, ZeroCredentialHash {}.abi_encode());
    }

    #[test]
    fn cannot_revoke_twice() {
        let mut state = RegistryState { admin: addr(1), ..Default::default() };
        let credential = hash(1);
        state.revoke_credential(addr(1), credential, 1_700_000_001).unwrap();
        let err = state.revoke_credential(addr(1), credential, 1_700_000_002).unwrap_err();
        assert_eq!(err, AlreadyRevoked {}.abi_encode());
    }

    #[test]
    fn rejects_timestamp_larger_than_uint40() {
        let mut state = RegistryState { admin: addr(1), ..Default::default() };
        let too_large = (1u64 << 40) + 1;
        let err = state.revoke_credential(addr(1), hash(2), too_large).unwrap_err();
        assert_eq!(err, TimestampOverflow {}.abi_encode());
    }
}
