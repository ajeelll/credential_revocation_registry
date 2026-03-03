import { createPublicClient, http, isHash } from "viem";
import { arbitrum, arbitrumSepolia } from "viem/chains";
import registryAbi from "../abi/credential_revocation_registry.abi.json";
import deployments from "../deployments.json";

type NetworkName = "arbitrumSepolia" | "arbitrumOne";

async function main() {
  const [, , credentialHash, networkArg = "arbitrumSepolia"] = process.argv;
  if (!credentialHash || !isHash(credentialHash)) {
    throw new Error("Usage: tsx scripts/verifyCredential.ts <0x_bytes32_hash> [arbitrumSepolia|arbitrumOne]");
  }

  const network = networkArg as NetworkName;
  const deployConfig = deployments.networks[network];
  if (!deployConfig || deployConfig.address === "TBD_AFTER_DEPLOY") {
    throw new Error(`Missing deployment address for network: ${network}`);
  }

  const chain = network === "arbitrumOne" ? arbitrum : arbitrumSepolia;
  const client = createPublicClient({
    chain,
    transport: http(deployConfig.rpcUrl),
  });

  const [revoked, revokedAt] = await Promise.all([
    client.readContract({
      address: deployConfig.address as `0x${string}`,
      abi: registryAbi,
      functionName: "isRevoked",
      args: [credentialHash as `0x${string}`],
    }),
    client.readContract({
      address: deployConfig.address as `0x${string}`,
      abi: registryAbi,
      functionName: "revokedAt",
      args: [credentialHash as `0x${string}`],
    }),
  ]);

  if (!revoked) {
    console.log("Credential status: VALID (not revoked)");
    return;
  }

  const ts = Number(revokedAt);
  console.log("Credential status: REVOKED");
  console.log(`revokedAt (unix): ${ts}`);
  console.log(`revokedAt (iso): ${new Date(ts * 1000).toISOString()}`);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
