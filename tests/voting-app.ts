import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { VotingApp } from "../target/types/voting_app";
import { expect } from "chai";

describe("Voting App", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.votingApp as Program<VotingApp>;

  const pollId = new anchor.BN(1);
  const startDate = new Date();
  const endDate = new Date(startDate);
  endDate.setDate(startDate.getDate() + 7); // 7 days expiry

  before(async () => {
    await program.methods
      .createPoll(
        pollId,
        "Your favorite cricket player?",
        "Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry's standard dummy text ever since the 1500s",
        new anchor.BN(Math.floor(startDate.getTime() / 1000)),
        new anchor.BN(Math.floor(endDate.getTime() / 1000))
      )
      .rpc();
  });

  it("Should create poll", async () => {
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
    expect(pollDetails.startDate.toNumber()).to.be.equal(
      Math.floor(startDate.getTime() / 1000)
    );
    expect(pollDetails.endDate.toNumber()).to.be.equal(
      Math.floor(endDate.getTime() / 1000)
    );
    expect(pollDetails.totalCandidates.toNumber()).to.be.equal(0);
  });

  describe("Create Candidate", () => {
    const CANDIDATE_1 = "AB de Villiers";
    const CANDIDATE_2 = "Virat Kohli";

    before(async () => {
      await Promise.all([
        await program.methods.registerCandidate(CANDIDATE_1, pollId).rpc(),
        await program.methods.registerCandidate(CANDIDATE_2, pollId).rpc(),
      ]);
    });

    it("Should create candidates for poll", async () => {
      const [pollAddress] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("poll"), pollId.toArrayLike(Buffer, "le", 8)],
        program.programId
      );

      const [candidateAccount] = anchor.web3.PublicKey.findProgramAddressSync(
        [
          Buffer.from("candidate"),
          pollId.toArrayLike(Buffer, "le", 8),
          Buffer.from(CANDIDATE_1),
        ],
        program.programId
      );

      const pollDetails = await program.account.poll.fetch(pollAddress);
      const candidateDetails = await program.account.candidate.fetch(
        candidateAccount
      );

      expect(pollDetails.totalCandidates.toNumber()).to.be.equal(2);

      expect(candidateDetails.name).to.be.equal(CANDIDATE_1);
      expect(candidateDetails.totalVotes.toNumber()).to.be.equal(0);
      expect(candidateDetails.poll.toBase58()).to.be.equal(
        pollAddress.toBase58()
      );
    });

    describe("Vote", () => {
      const signer2 = anchor.web3.Keypair.generate();
      const signer3 = anchor.web3.Keypair.generate();

      before(async () => {
        await anchor
          .getProvider()
          .connection.requestAirdrop(signer2.publicKey, 1000000000);
        await anchor
          .getProvider()
          .connection.requestAirdrop(signer3.publicKey, 1000000000);

        await Promise.all([
          await program.methods.vote(CANDIDATE_1, pollId).rpc(),
          await program.methods
            .vote(CANDIDATE_1, pollId)
            .accounts({ signer: signer2.publicKey })
            .signers([signer2])
            .rpc(),
          await program.methods
            .vote(CANDIDATE_2, pollId)
            .accounts({ signer: signer3.publicKey })
            .signers([signer3])
            .rpc(),
        ]);
      });

      it("Should vote for candidate 1", async () => {
        const [candidateAccount] = anchor.web3.PublicKey.findProgramAddressSync(
          [
            Buffer.from("candidate"),
            pollId.toArrayLike(Buffer, "le", 8),
            Buffer.from(CANDIDATE_1),
          ],
          program.programId
        );

        const candidateDetails = await program.account.candidate.fetch(
          candidateAccount
        );

        expect(candidateDetails.totalVotes.toNumber()).to.be.equal(2);
      });

      it("Should vote for candidate 2", async () => {
        const [candidateAccount] = anchor.web3.PublicKey.findProgramAddressSync(
          [
            Buffer.from("candidate"),
            pollId.toArrayLike(Buffer, "le", 8),
            Buffer.from(CANDIDATE_2),
          ],
          program.programId
        );

        const candidateDetails = await program.account.candidate.fetch(
          candidateAccount
        );

        expect(candidateDetails.totalVotes.toNumber()).to.be.equal(1);
      });

      it("Should fetch voter details", async () => {
        const [voterPdaAccount] = anchor.web3.PublicKey.findProgramAddressSync(
          [
            Buffer.from("voter"),
            pollId.toArrayLike(Buffer, "le", 8),
            signer2.publicKey.toBuffer(),
          ],
          program.programId
        );

        const voterDetails = await program.account.voter.fetch(voterPdaAccount);

        expect(voterDetails.account.toBase58()).to.be.equal(
          signer2.publicKey.toBase58()
        );
        expect(voterDetails.candidateName).to.be.equal(CANDIDATE_1);
        expect(voterDetails.pollId.toNumber()).to.be.equal(pollId.toNumber());
      });

      it("Should throw error if an account tries voting twice", async () => {
        try {
          await program.methods.vote(CANDIDATE_1, pollId).rpc();
        } catch (err) {
          expect(err.message).to.include("already in use");
        }
      });
    });
  });
});
