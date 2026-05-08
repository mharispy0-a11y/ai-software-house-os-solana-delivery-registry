import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { expect } from "chai";

// After running `anchor build`, Anchor generates the IDL type under target/types.
// eslint-disable-next-line @typescript-eslint/no-var-requires
const idl = require("../target/idl/ai_software_house_delivery_registry.json");

describe("ai_software_house_delivery_registry", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = new Program(idl, provider) as Program;
  const owner = provider.wallet.publicKey;

  const projectId = `PRJ-SOLANA-DEMO-${Date.now()}`;
  const businessName = "NovaMint";
  const websiteUrl = "https://mharispy0-a11y.github.io/novamint-x2ajtw/";
  const repoUrl = "https://github.com/mharispy0-a11y/novamint-x2ajtw";
  const initialStatus = "deployed";

  const [deliveryRecordPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("delivery"), owner.toBuffer(), Buffer.from(projectId)],
    program.programId
  );

  it("initializes a delivery record", async () => {
    await program.methods
      .initializeDelivery(
        projectId,
        businessName,
        websiteUrl,
        repoUrl,
        initialStatus
      )
      .accounts({
        deliveryRecord: deliveryRecordPda,
        owner,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const record = await program.account.deliveryRecord.fetch(deliveryRecordPda);

    expect(record.projectId).to.equal(projectId);
    expect(record.businessName).to.equal(businessName);
    expect(record.websiteUrl).to.equal(websiteUrl);
    expect(record.repoUrl).to.equal(repoUrl);
    expect(record.status).to.equal(initialStatus);
    expect(record.owner.toBase58()).to.equal(owner.toBase58());
    expect(record.createdAt.toNumber()).to.be.greaterThan(0);
  });

  it("updates delivery status", async () => {
    await program.methods
      .updateStatus(projectId, "delivered")
      .accounts({
        deliveryRecord: deliveryRecordPda,
        owner,
      })
      .rpc();

    const record = await program.account.deliveryRecord.fetch(deliveryRecordPda);
    expect(record.status).to.equal("delivered");
  });
});
