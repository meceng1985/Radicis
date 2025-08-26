use scrypto::prelude::*;

#[blueprint]
mod validator_registry {
    struct ValidatorRegistry;

    impl ValidatorRegistry {
        pub fn new() -> (ComponentAddress, Bucket) {
            // Create the owner badge
            let badge_bucket = ResourceBuilder::new_fungible(OwnerRole::None)
                .metadata(ModuleConfig {
                    init: metadata_init! {
                        "name" => "fxtryant Owner Badge", locked;
                    },
                    roles: RoleAssignmentInit::new(),
                })
                .mint_initial_supply(1);
            
            let fxtryant_owner_badge = badge_bucket.resource_address();
            
            // Create the component with the owner badge rule
            let component = Self {}
                .instantiate()
                .prepare_to_globalize(OwnerRole::Updatable(rule!(require(fxtryant_owner_badge))))
                .globalize();
            
            // Return both the component address AND the owner badge bucket
            (component.address(), badge_bucket.into())
        }

        pub fn hello(&self) -> String {
            "Hello from fxtryant".to_string()
        }
    }
}
