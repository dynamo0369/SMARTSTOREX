#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Product structure representing an NFT-backed item
#[contracttype]
#[derive(Clone)]
pub struct Product {
    pub product_id: u64,
    pub name: String,
    pub description: String,
    pub price: u64,
    pub owner: Address,
    pub is_available: bool,
    pub created_at: u64,
}

// Store statistics
#[contracttype]
#[derive(Clone)]
pub struct StoreStats {
    pub total_products: u64,
    pub total_sales: u64,
    pub active_listings: u64,
}

// Storage keys
const PRODUCT_COUNT: Symbol = symbol_short!("PROD_CNT");
const STORE_STATS: Symbol = symbol_short!("STATS");

#[contracttype]
pub enum ProductBook {
    Product(u64)
}

#[contract]
pub struct SmartStoreXContract;

#[contractimpl]
impl SmartStoreXContract {

    // Function to register/mint a new product NFT
    pub fn register_product(
        env: Env, 
        seller: Address, 
        name: String, 
        description: String, 
        price: u64
    ) -> u64 {
        // Authenticate the seller
        seller.require_auth();

        // Get and increment product count
        let mut product_count: u64 = env.storage().instance().get(&PRODUCT_COUNT).unwrap_or(0);
        product_count += 1;

        // Get current timestamp
        let timestamp = env.ledger().timestamp();

        // Create new product NFT
        let new_product = Product {
            product_id: product_count,
            name,
            description,
            price,
            owner: seller.clone(),
            is_available: true,
            created_at: timestamp,
        };

        // Update store statistics
        let mut stats = Self::get_store_stats(env.clone());
        stats.total_products += 1;
        stats.active_listings += 1;

        // Store the product and stats
        env.storage().instance().set(&ProductBook::Product(product_count), &new_product);
        env.storage().instance().set(&STORE_STATS, &stats);
        env.storage().instance().set(&PRODUCT_COUNT, &product_count);
        
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Product NFT minted with ID: {}", product_count);
        
        product_count
    }

    // Function to transfer ownership (purchase product)
    pub fn purchase_product(env: Env, buyer: Address, product_id: u64) {
        // Authenticate the buyer
        buyer.require_auth();

        // Retrieve the product
        let mut product = Self::view_product(env.clone(), product_id);

        // Validate purchase conditions
        if product.product_id == 0 {
            log!(&env, "Product not found!");
            panic!("Product does not exist!");
        }

        if !product.is_available {
            log!(&env, "Product already sold!");
            panic!("Product is not available!");
        }

        if product.owner == buyer {
            log!(&env, "Cannot buy your own product!");
            panic!("Cannot purchase own product!");
        }

        // Transfer ownership
        product.owner = buyer.clone();
        product.is_available = false;

        // Update store statistics
        let mut stats = Self::get_store_stats(env.clone());
        stats.total_sales += 1;
        stats.active_listings -= 1;

        // Save updated data
        env.storage().instance().set(&ProductBook::Product(product_id), &product);
        env.storage().instance().set(&STORE_STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Product ID: {} purchased successfully by new owner", product_id);
    }

    // Function to view product details
    pub fn view_product(env: Env, product_id: u64) -> Product {
        let key = ProductBook::Product(product_id);
        
        env.storage().instance().get(&key).unwrap_or(Product {
            product_id: 0,
            name: String::from_str(&env, "Not_Found"),
            description: String::from_str(&env, "Not_Found"),
            price: 0,
            owner: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            is_available: false,
            created_at: 0,
        })
    }

    // Function to get store statistics
    pub fn get_store_stats(env: Env) -> StoreStats {
        env.storage().instance().get(&STORE_STATS).unwrap_or(StoreStats {
            total_products: 0,
            total_sales: 0,
            active_listings: 0,
        })
    }
}