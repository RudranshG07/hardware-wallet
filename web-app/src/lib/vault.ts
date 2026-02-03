import * as StellarSdk from '@stellar/stellar-sdk'

const HORIZON_URL = 'https://horizon-testnet.stellar.org'
const NETWORK = StellarSdk.Networks.TESTNET
const VAULT_ADDRESS = 'GAUBEVSJBCR3LYNIK2JUQYWNEFLE43E73MBD3ZEXL6Q43EPHSERZXVNY'
const USDC_ISSUER = 'GDZXL3O4S2PKLFVNX4WATTJSMYW2Y2ZGTNDKGFYA6AVTZ4WBIYC4KTK6'

const server = new StellarSdk.Horizon.Server(HORIZON_URL)

export async function getVaultBalance(): Promise<string> {
  try {
    const account = await server.loadAccount(VAULT_ADDRESS)
    const native = account.balances.find((b: any) => b.asset_type === 'native')
    return native ? native.balance : '0'
  } catch (e: any) {
    if (e.response?.status === 404) return '0'
    throw e
  }
}

export async function getPoolReserves(): Promise<{ xlm: string; usdc: string }> {
  try {
    const account = await server.loadAccount(VAULT_ADDRESS)
    const native = account.balances.find((b: any) => b.asset_type === 'native')
    const usdc = account.balances.find((b: any) =>
      b.asset_code === 'USDC' && b.asset_issuer === USDC_ISSUER
    )
    return {
      xlm: native ? native.balance : '0',
      usdc: usdc ? usdc.balance : '0'
    }
  } catch (e: any) {
    return { xlm: '0', usdc: '0' }
  }
}

export function getSwapQuote(amountIn: number, xlmToUsdc: boolean, reserveXlm: number, reserveUsdc: number): number {
  if (reserveXlm <= 0 || reserveUsdc <= 0) return 0
  const fee = 0.997 // 0.3% fee
  if (xlmToUsdc) {
    return (amountIn * fee * reserveUsdc) / (reserveXlm + amountIn * fee)
  } else {
    return (amountIn * fee * reserveXlm) / (reserveUsdc + amountIn * fee)
  }
}

export async function buildDepositTx(sourcePublicKey: string, amount: string): Promise<{ tx: StellarSdk.Transaction; hash: string }> {
  const account = await server.loadAccount(sourcePublicKey)
  const tx = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase: NETWORK
  })
    .addOperation(StellarSdk.Operation.payment({
      destination: VAULT_ADDRESS,
      asset: StellarSdk.Asset.native(),
      amount
    }))
    .setTimeout(180)
    .build()

  const hashBytes = tx.hash()
  const hash = btoa(String.fromCharCode(...hashBytes))
  return { tx, hash }
}

export async function buildSwapTx(sourcePublicKey: string, amount: string, xlmToUsdc: boolean): Promise<{ tx: StellarSdk.Transaction; hash: string }> {
  const account = await server.loadAccount(sourcePublicKey)
  const builder = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase: NETWORK
  })

  if (xlmToUsdc) {
    // send XLM to pool, receive USDC back
    builder.addOperation(StellarSdk.Operation.payment({
      destination: VAULT_ADDRESS,
      asset: StellarSdk.Asset.native(),
      amount
    }))
  } else {
    // send USDC to pool, receive XLM back
    const usdc = new StellarSdk.Asset('USDC', USDC_ISSUER)
    builder.addOperation(StellarSdk.Operation.payment({
      destination: VAULT_ADDRESS,
      asset: usdc,
      amount
    }))
  }

  const tx = builder.setTimeout(180).build()
  const hashBytes = tx.hash()
  const hash = btoa(String.fromCharCode(...hashBytes))
  return { tx, hash }
}

export async function hasUsdcTrustline(publicKey: string): Promise<boolean> {
  try {
    const account = await server.loadAccount(publicKey)
    return account.balances.some((b: any) =>
      b.asset_code === 'USDC' && b.asset_issuer === USDC_ISSUER
    )
  } catch {
    return false
  }
}

export async function buildTrustlineTx(sourcePublicKey: string): Promise<{ tx: StellarSdk.Transaction; hash: string }> {
  const account = await server.loadAccount(sourcePublicKey)
  const usdc = new StellarSdk.Asset('USDC', USDC_ISSUER)
  const tx = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase: NETWORK
  })
    .addOperation(StellarSdk.Operation.changeTrust({ asset: usdc }))
    .setTimeout(180)
    .build()

  const hashBytes = tx.hash()
  const hash = btoa(String.fromCharCode(...hashBytes))
  return { tx, hash }
}

export function getVaultAddress(): string {
  return VAULT_ADDRESS
}

export function getUsdcIssuer(): string {
  return USDC_ISSUER
}

export async function getUsdcBalance(publicKey: string): Promise<string> {
  try {
    const account = await server.loadAccount(publicKey)
    const usdc = account.balances.find((b: any) =>
      b.asset_code === 'USDC' && b.asset_issuer === USDC_ISSUER
    )
    return usdc ? usdc.balance : '0'
  } catch {
    return '0'
  }
}

export async function buildWithdrawTx(sourcePublicKey: string, amount: string): Promise<{ tx: StellarSdk.Transaction; hash: string }> {
  const account = await server.loadAccount(VAULT_ADDRESS)
  const tx = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase: NETWORK
  })
    .addOperation(StellarSdk.Operation.payment({
      destination: sourcePublicKey,
      asset: StellarSdk.Asset.native(),
      amount
    }))
    .setTimeout(180)
    .build()

  const hashBytes = tx.hash()
  const hash = btoa(String.fromCharCode(...hashBytes))
  return { tx, hash }
}
