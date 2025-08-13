import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { VotingApp } from "../target/types/voting_app";
import { expect } from "chai";

describe("voting-app", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.votingApp as Program<VotingApp>;

  it("Create Poll", async () => {
    // Add your test here.
    const startDate = new Date();
    const endDate = new Date(startDate);
    endDate.setDate(startDate.getDate() + 7); // 7 days expiry
    const pollId = new anchor.BN(1);

    await program.methods
      .createPoll(
        pollId,
        "Your favorite cricket player?",
        "Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry's standard dummy text ever since the 1500s",
        new anchor.BN(startDate.getTime()),
        new anchor.BN(endDate.getTime())
      )
      .rpc();

    const [pollAddress] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("poll"), pollId.toArrayLike(Buffer, "le", 8)],
      program.programId
    );

    const pollDetails = await program.account.poll.fetch(pollAddress);

    expect(pollDetails.id.toNumber()).to.be.equal(pollId.toNumber());
    expect(pollDetails.title).to.be.equal("Your favorite cricket player?");
    expect(pollDetails.description).to.be.equal(
      `Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry's standard dummy text ever since the 1500s`
    );
    expect(pollDetails.startDate.toNumber()).to.be.equal(startDate.getTime());
    expect(pollDetails.endDate.toNumber()).to.be.equal(endDate.getTime());
    expect(pollDetails.totalCandidates.toNumber()).to.be.equal(0);
  });
});
