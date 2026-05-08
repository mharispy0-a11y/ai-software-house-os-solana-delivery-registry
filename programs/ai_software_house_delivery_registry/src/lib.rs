use anchor_lang::prelude::*;

// Replace this local placeholder with the real deployed devnet Program ID after `anchor deploy`.
// Then also update Anchor.toml and README.md.
declare_id!("11111111111111111111111111111111");

const MAX_PROJECT_ID_LEN: usize = 64;
const MAX_BUSINESS_NAME_LEN: usize = 100;
const MAX_WEBSITE_URL_LEN: usize = 200;
const MAX_REPO_URL_LEN: usize = 200;
const MAX_STATUS_LEN: usize = 32;

#[program]
pub mod ai_software_house_delivery_registry {
    use super::*;

    pub fn initialize_delivery(
        ctx: Context<InitializeDelivery>,
        project_id: String,
        business_name: String,
        website_url: String,
        repo_url: String,
        status: String,
    ) -> Result<()> {
        validate_delivery_inputs(
            &project_id,
            &business_name,
            &website_url,
            &repo_url,
            &status,
        )?;

        let delivery_record = &mut ctx.accounts.delivery_record;
        let clock = Clock::get()?;

        delivery_record.project_id = project_id;
        delivery_record.business_name = business_name;
        delivery_record.website_url = website_url;
        delivery_record.repo_url = repo_url;
        delivery_record.status = status;
        delivery_record.owner = ctx.accounts.owner.key();
        delivery_record.created_at = clock.unix_timestamp;
        delivery_record.bump = ctx.bumps.delivery_record;

        Ok(())
    }

    pub fn update_status(
        ctx: Context<UpdateStatus>,
        project_id: String,
        new_status: String,
    ) -> Result<()> {
        require!(
            project_id == ctx.accounts.delivery_record.project_id,
            DeliveryRegistryError::ProjectIdMismatch
        );

        require!(
            !new_status.trim().is_empty(),
            DeliveryRegistryError::EmptyStatus
        );

        require!(
            new_status.len() <= MAX_STATUS_LEN,
            DeliveryRegistryError::StatusTooLong
        );

        ctx.accounts.delivery_record.status = new_status;

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(project_id: String)]
pub struct InitializeDelivery<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + DeliveryRecord::INIT_SPACE,
        seeds = [b"delivery", owner.key().as_ref(), project_id.as_bytes()],
        bump
    )]
    pub delivery_record: Account<'info, DeliveryRecord>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(project_id: String)]
pub struct UpdateStatus<'info> {
    #[account(
        mut,
        seeds = [b"delivery", owner.key().as_ref(), project_id.as_bytes()],
        bump = delivery_record.bump,
        has_one = owner
    )]
    pub delivery_record: Account<'info, DeliveryRecord>,

    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct DeliveryRecord {
    #[max_len(64)]
    pub project_id: String,

    #[max_len(100)]
    pub business_name: String,

    #[max_len(200)]
    pub website_url: String,

    #[max_len(200)]
    pub repo_url: String,

    #[max_len(32)]
    pub status: String,

    pub owner: Pubkey,
    pub created_at: i64,
    pub bump: u8,
}

fn validate_delivery_inputs(
    project_id: &str,
    business_name: &str,
    website_url: &str,
    repo_url: &str,
    status: &str,
) -> Result<()> {
    require!(
        !project_id.trim().is_empty(),
        DeliveryRegistryError::EmptyProjectId
    );
    require!(
        !business_name.trim().is_empty(),
        DeliveryRegistryError::EmptyBusinessName
    );
    require!(
        !website_url.trim().is_empty(),
        DeliveryRegistryError::EmptyWebsiteUrl
    );
    require!(
        !repo_url.trim().is_empty(),
        DeliveryRegistryError::EmptyRepoUrl
    );
    require!(!status.trim().is_empty(), DeliveryRegistryError::EmptyStatus);

    require!(
        project_id.len() <= MAX_PROJECT_ID_LEN,
        DeliveryRegistryError::ProjectIdTooLong
    );
    require!(
        business_name.len() <= MAX_BUSINESS_NAME_LEN,
        DeliveryRegistryError::BusinessNameTooLong
    );
    require!(
        website_url.len() <= MAX_WEBSITE_URL_LEN,
        DeliveryRegistryError::WebsiteUrlTooLong
    );
    require!(
        repo_url.len() <= MAX_REPO_URL_LEN,
        DeliveryRegistryError::RepoUrlTooLong
    );
    require!(status.len() <= MAX_STATUS_LEN, DeliveryRegistryError::StatusTooLong);

    Ok(())
}

#[error_code]
pub enum DeliveryRegistryError {
    #[msg("Project ID cannot be empty")]
    EmptyProjectId,

    #[msg("Business name cannot be empty")]
    EmptyBusinessName,

    #[msg("Website URL cannot be empty")]
    EmptyWebsiteUrl,

    #[msg("Repository URL cannot be empty")]
    EmptyRepoUrl,

    #[msg("Status cannot be empty")]
    EmptyStatus,

    #[msg("Project ID is too long")]
    ProjectIdTooLong,

    #[msg("Business name is too long")]
    BusinessNameTooLong,

    #[msg("Website URL is too long")]
    WebsiteUrlTooLong,

    #[msg("Repository URL is too long")]
    RepoUrlTooLong,

    #[msg("Status is too long")]
    StatusTooLong,

    #[msg("Project ID does not match the delivery record")]
    ProjectIdMismatch,
}
