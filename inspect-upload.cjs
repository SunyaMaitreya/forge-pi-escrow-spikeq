const fs = require("fs");
const {
  TransactionBuilder
} = require("@stellar/stellar-sdk");

try {
  const xdr = fs.readFileSync(
    "/tmp/pi-upload-unsigned.xdr",
    "utf8"
  ).trim();

  const tx = TransactionBuilder.fromXDR(
    xdr,
    "Pi Testnet"
  );

  console.log("===== TRANSACTION INSPECTION =====");
  console.log("Source:", tx.source);
  console.log("Sequence:", tx.sequence);
  console.log("Fee:", tx.fee);
  console.log("Operations:", tx.operations.length);

  tx.operations.forEach((op, index) => {
    console.log(`Operation ${index + 1}:`, op.type);
  });

  console.log("Signatures:", tx.signatures.length);
  console.log("XDR parsing: SUCCESS");
} catch (error) {
  console.error("XDR parsing: FAILED");
  console.error(error.message);
  process.exitCode = 1;
}
