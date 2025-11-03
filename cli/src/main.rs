use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use clmm_api::prelude::*;
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};
use std::str::FromStr;
use steel::{AccountDeserialize, Instruction};

#[derive(Parser)]
#[command(name = "clmm")]
#[command(about = "CLI for interacting with the CLMM program", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// RPC endpoint URL
    #[arg(long, global = true, default_value = "http://localhost:8899")]
    rpc_url: String,

    /// Keypair file path (required for transactions)
    #[arg(long, global = true, default_value = "~/.config/solana/id.json")]
    keypair: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new pool
    InitPool {
        /// Tick spacing
        #[arg(long)]
        tick_spacing: u64,
        /// Fee rate
        #[arg(long)]
        fee_rate: u64,
        /// Protocol fee rate
        #[arg(long)]
        protocol_fee_rate: u64,
        /// Initial sqrt price (Q64.64 format)
        #[arg(long)]
        initial_sqrt_price: u64,
        /// Token mint A address
        #[arg(long)]
        token_mint_a: String,
        /// Token mint B address
        #[arg(long)]
        token_mint_b: String,
        /// Dry run - only display the instruction without sending
        #[arg(long, default_value = "false")]
        dry_run: bool,
    },
    /// Initialize a new position
    #[command(allow_negative_numbers = true)]
    InitPosition {
        /// Lower tick index
        #[arg(long)]
        tick_lower_index: i64,
        /// Upper tick index
        #[arg(long)]
        tick_upper_index: i64,
        /// Token mint A address
        #[arg(long)]
        token_mint_a: String,
        /// Token mint B address
        #[arg(long)]
        token_mint_b: String,
        /// Dry run - only display the instruction without sending
        #[arg(long, default_value = "false")]
        dry_run: bool,
    },
    /// Increase liquidity in a position
    IncreaseLiquidity {
        /// Liquidity amount
        #[arg(long)]
        liquidity: u64,
        /// Maximum token A amount
        #[arg(long)]
        token_max_a: u64,
        /// Maximum token B amount
        #[arg(long)]
        token_max_b: u64,
        /// Signer vault A address
        #[arg(long)]
        signer_vault_a: String,
        /// Signer vault B address
        #[arg(long)]
        signer_vault_b: String,
        /// Token mint A address
        #[arg(long)]
        token_mint_a: String,
        /// Token mint B address
        #[arg(long)]
        token_mint_b: String,
        /// Dry run - only display the instruction without sending
        #[arg(long, default_value = "false")]
        dry_run: bool,
    },
    /// Execute a swap
    Swap {
        /// Input amount
        #[arg(long)]
        input_amount: u64,
        /// Minimum output amount
        #[arg(long)]
        min_output_amount: u64,
        /// Direction: true for A to B, false for B to A
        #[arg(long)]
        a_to_b: bool,
        /// Signer vault A address
        #[arg(long)]
        signer_vault_a: String,
        /// Signer vault B address
        #[arg(long)]
        signer_vault_b: String,
        /// Token mint A address
        #[arg(long)]
        token_mint_a: String,
        /// Token mint B address
        #[arg(long)]
        token_mint_b: String,
        /// Dry run - only display the instruction without sending
        #[arg(long, default_value = "false")]
        dry_run: bool,
    },
    /// Display pool PDA data for given token mints
    PoolPda {
        /// Token mint A address
        #[arg(long)]
        token_mint_a: String,
        /// Token mint B address
        #[arg(long)]
        token_mint_b: String,
    },
    /// Display position PDA data for given token mints
    PositionPda {
        /// Token mint A address
        #[arg(long)]
        token_mint_a: String,
        /// Token mint B address
        #[arg(long)]
        token_mint_b: String,
    },
    /// Calculate liquidity from delta A for your position
    GetLiquidityFromDeltaA {
        /// Delta A amount
        #[arg(long)]
        delta_a: u64,
        /// Token mint A address
        #[arg(long)]
        token_mint_a: String,
        /// Token mint B address
        #[arg(long)]
        token_mint_b: String,
    },
    /// Calculate liquidity from delta B for your position
    GetLiquidityFromDeltaB {
        /// Delta B  amount
        #[arg(long)]
        delta_b: u64,
        /// Token mint A address
        #[arg(long)]
        token_mint_a: String,
        /// Token mint B address
        #[arg(long)]
        token_mint_b: String,
    },
}

fn parse_pubkey(s: &str) -> Result<Pubkey> {
    Pubkey::from_str(s).context(format!("Invalid pubkey: {}", s))
}

fn load_keypair(path: &str) -> Result<Keypair> {
    // Expand tilde to home directory
    let expanded_path = if path.starts_with("~") {
        let home = std::env::var("HOME")
            .context("Failed to get HOME environment variable for tilde expansion")?;
        path.replacen("~", &home, 1)
    } else {
        path.to_string()
    };

    let file_content = std::fs::read_to_string(&expanded_path)
        .context(format!("Failed to read keypair file: {}", expanded_path))?;

    // Parse as JSON array (standard Solana keypair format: [u8; 64])
    let json_bytes: Vec<u8> =
        serde_json::from_str(&file_content).context("Failed to parse keypair as JSON array")?;

    if json_bytes.len() != 64 {
        return Err(anyhow::anyhow!(
            "Keypair must be 64 bytes, got {} bytes",
            json_bytes.len()
        ));
    }

    Keypair::try_from(&json_bytes[..]).context("Failed to create keypair from bytes")
}

fn send_transaction(rpc_url: &str, keypair: &Keypair, instruction: Instruction) -> Result<String> {
    let client = RpcClient::new_with_commitment(rpc_url.to_string(), CommitmentConfig::confirmed());

    let recent_blockhash = client
        .get_latest_blockhash()
        .context("Failed to get recent blockhash")?;

    let mut transaction = Transaction::new_with_payer(&[instruction], Some(&keypair.pubkey()));

    transaction.sign(&[keypair], recent_blockhash);

    let signature = client
        .send_and_confirm_transaction(&transaction)
        .context("Failed to send transaction")?;

    Ok(signature.to_string())
}

fn print_instruction_details(instruction: &Instruction) {
    println!("Program ID: {}", instruction.program_id);
    println!("Accounts ({}):", instruction.accounts.len());
    for (i, account) in instruction.accounts.iter().enumerate() {
        println!(
            "  {}: {} (writable: {}, signer: {})",
            i, account.pubkey, account.is_writable, account.is_signer
        );
    }
    println!("Data length: {} bytes", instruction.data.len());
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::InitPool {
            tick_spacing,
            fee_rate,
            protocol_fee_rate,
            initial_sqrt_price,
            token_mint_a,
            token_mint_b,
            dry_run,
        } => {
            let mint_a = parse_pubkey(token_mint_a)?;
            let mint_b = parse_pubkey(token_mint_b)?;

            let keypair = cli
                .keypair
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("--keypair is required for transactions"))?;
            let keypair = load_keypair(keypair)?;

            let instruction = init_pool(
                *tick_spacing,
                *fee_rate,
                *protocol_fee_rate,
                *initial_sqrt_price,
                keypair.pubkey(),
                mint_a,
                mint_b,
            );

            println!("InitPool Instruction:");
            print_instruction_details(&instruction);

            if !dry_run {
                let signature = send_transaction(&cli.rpc_url, &keypair, instruction)?;
                println!("Transaction sent! Signature: {}", signature);
            } else {
                println!("(Dry run - transaction not sent)");
            }
        }
        Commands::InitPosition {
            tick_lower_index,
            tick_upper_index,
            token_mint_a,
            token_mint_b,
            dry_run,
        } => {
            let mint_a = parse_pubkey(token_mint_a)?;
            let mint_b = parse_pubkey(token_mint_b)?;

            let keypair = cli
                .keypair
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("--keypair is required for transactions"))?;
            let keypair = load_keypair(keypair)?;

            let instruction = init_position(
                *tick_lower_index,
                *tick_upper_index,
                keypair.pubkey(),
                mint_a,
                mint_b,
            );

            println!("InitPosition Instruction:");
            print_instruction_details(&instruction);

            if !dry_run {
                let signature = send_transaction(&cli.rpc_url, &keypair, instruction)?;
                println!("Transaction sent! Signature: {}", signature);
            } else {
                println!("(Dry run - transaction not sent)");
            }
        }
        Commands::IncreaseLiquidity {
            liquidity,
            token_max_a,
            token_max_b,
            signer_vault_a,
            signer_vault_b,
            token_mint_a,
            token_mint_b,
            dry_run,
        } => {
            let mint_a = parse_pubkey(token_mint_a)?;
            let mint_b = parse_pubkey(token_mint_b)?;
            let vault_a = parse_pubkey(signer_vault_a)?;
            let vault_b = parse_pubkey(signer_vault_b)?;

            let keypair = cli
                .keypair
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("--keypair is required for transactions"))?;
            let keypair = load_keypair(keypair)?;

            let instruction = increase_liquidity(
                *liquidity,
                *token_max_a,
                *token_max_b,
                keypair.pubkey(),
                vault_a,
                vault_b,
                mint_a,
                mint_b,
            );

            println!("IncreaseLiquidity Instruction:");
            print_instruction_details(&instruction);

            if !dry_run {
                let signature = send_transaction(&cli.rpc_url, &keypair, instruction)?;
                println!("Transaction sent! Signature: {}", signature);
            } else {
                println!("(Dry run - transaction not sent)");
            }
        }
        Commands::Swap {
            input_amount,
            min_output_amount,
            a_to_b,
            signer_vault_a,
            signer_vault_b,
            token_mint_a,
            token_mint_b,
            dry_run,
        } => {
            let mint_a = parse_pubkey(token_mint_a)?;
            let mint_b = parse_pubkey(token_mint_b)?;
            let vault_a = parse_pubkey(signer_vault_a)?;
            let vault_b = parse_pubkey(signer_vault_b)?;

            let keypair = cli
                .keypair
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("--keypair is required for transactions"))?;
            let keypair = load_keypair(keypair)?;

            let instruction = swap(
                *input_amount,
                *min_output_amount,
                *a_to_b,
                keypair.pubkey(),
                vault_a,
                vault_b,
                mint_a,
                mint_b,
            );

            println!("Swap Instruction:");
            print_instruction_details(&instruction);

            if !dry_run {
                let signature = send_transaction(&cli.rpc_url, &keypair, instruction)?;
                println!("Transaction sent! Signature: {}", signature);
            } else {
                println!("(Dry run - transaction not sent)");
            }
        }
        Commands::PoolPda {
            token_mint_a,
            token_mint_b,
        } => {
            let client = RpcClient::new_with_commitment(
                cli.rpc_url.to_string(),
                CommitmentConfig::confirmed(),
            );
            let token_mint_a = parse_pubkey(token_mint_a)?;
            let token_mint_b = parse_pubkey(token_mint_b)?;
            let pool = pool_pda(token_mint_a, token_mint_b).0;
            let pool_data = client.get_account_data(&pool)?;
            let pool_data = Pool::try_from_bytes(&pool_data)?;
            println!("Pool data: {:?}", pool_data);
        }
        Commands::PositionPda {
            token_mint_a,
            token_mint_b,
        } => {
            let client = RpcClient::new_with_commitment(
                cli.rpc_url.to_string(),
                CommitmentConfig::confirmed(),
            );
            let token_mint_a = parse_pubkey(token_mint_a)?;
            let token_mint_b = parse_pubkey(token_mint_b)?;
            let pool = pool_pda(token_mint_a, token_mint_b).0;
            let keypair = cli
                .keypair
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("--keypair is required for transactions"))?;
            let keypair = load_keypair(keypair)?;
            let position = position_pda(pool, keypair.pubkey()).0;
            let position_data = client.get_account_data(&position)?;
            let position_data = Position::try_from_bytes(&position_data)?;
            println!("Position data: {:?}", position_data);
        }
        Commands::GetLiquidityFromDeltaA {
            delta_a,
            token_mint_a,
            token_mint_b,
        } => {
            let keypair = cli
                .keypair
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("--keypair is required for transactions"))?;
            let keypair = load_keypair(keypair)?;

            let client = RpcClient::new_with_commitment(
                cli.rpc_url.to_string(),
                CommitmentConfig::confirmed(),
            );
            let token_mint_a = parse_pubkey(token_mint_a)?;
            let token_mint_b = parse_pubkey(token_mint_b)?;

            let pool = pool_pda(token_mint_a, token_mint_b).0;
            let pool_data = client.get_account_data(&pool)?;
            let pool_data = Pool::try_from_bytes(&pool_data)?;

            let position = position_pda(pool, keypair.pubkey()).0;
            let position_data = client.get_account_data(&position)?;
            let position_data = Position::try_from_bytes(&position_data)?;
            let sqrt_price_upper = sqrt_price_from_tick_index(position_data.tick_upper_index)?;

            let liquidity =
                get_liquidity_from_delta_a(*delta_a, pool_data.sqrt_price, sqrt_price_upper)
                    .context("Failed to calculate liquidity from delta A")?;
            println!("Liquidity: {}", liquidity);
        }
        Commands::GetLiquidityFromDeltaB {
            delta_b,
            token_mint_a,
            token_mint_b,
        } => {
            let keypair = cli
                .keypair
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("--keypair is required for transactions"))?;
            let keypair = load_keypair(keypair)?;

            let client = RpcClient::new_with_commitment(
                cli.rpc_url.to_string(),
                CommitmentConfig::confirmed(),
            );
            let token_mint_a = parse_pubkey(token_mint_a)?;
            let token_mint_b = parse_pubkey(token_mint_b)?;

            let pool = pool_pda(token_mint_a, token_mint_b).0;
            let pool_data = client.get_account_data(&pool)?;
            let pool_data = Pool::try_from_bytes(&pool_data)?;

            let position = position_pda(pool, keypair.pubkey()).0;
            let position_data = client.get_account_data(&position)?;
            let position_data = Position::try_from_bytes(&position_data)?;
            let sqrt_price_lower = sqrt_price_from_tick_index(position_data.tick_lower_index)?;

            let liquidity =
                get_liquidity_from_delta_b(*delta_b, sqrt_price_lower, pool_data.sqrt_price)
                    .context("Failed to calculate liquidity from delta B")?;
            println!("Liquidity: {}", liquidity);
        }
    }

    Ok(())
}
