import { useState, useEffect } from 'react'
import FaultyTerminal from './components/FaultyTerminal'
import { useWallet } from './hooks/useWallet'
import { getBalance, buildPaymentTx, submitTx, validateAddress } from './lib/stellar'

type Status = { msg: string; type: 'normal' | 'error' | 'success' }

function shortAddr(addr: string): string {
  if (!addr || addr.length < 16) return addr
  return addr.slice(0, 8) + '...' + addr.slice(-8)
}

export default function App() {
  const { connected, publicKey, connect, disconnect, sign } = useWallet()
  const [balance, setBalance] = useState('-')
  const [recipient, setRecipient] = useState('')
  const [amount, setAmount] = useState('')
  const [memo, setMemo] = useState('')
  const [status, setStatus] = useState<Status>({ msg: 'Ready', type: 'normal' })
  const [loading, setLoading] = useState(false)

  const serialSupported = 'serial' in navigator

  useEffect(() => {
    if (publicKey) {
      getBalance(publicKey)
        .then(b => setBalance(b + ' XLM'))
        .catch(() => setBalance('error'))
    }
  }, [publicKey])

  const handleConnect = async () => {
    if (connected) {
      await disconnect()
      setBalance('-')
      return
    }
    setStatus({ msg: 'Connecting...', type: 'normal' })
    const ok = await connect()
    if (ok) {
      setStatus({ msg: 'Connected', type: 'success' })
    } else {
      setStatus({ msg: 'Connection failed', type: 'error' })
    }
  }

  const handleSend = async () => {
    if (!recipient.trim()) {
      setStatus({ msg: 'Enter recipient', type: 'error' })
      return
    }
    if (!validateAddress(recipient.trim())) {
      setStatus({ msg: 'Invalid address', type: 'error' })
      return
    }
    if (!amount || isNaN(parseFloat(amount)) || parseFloat(amount) <= 0) {
      setStatus({ msg: 'Invalid amount', type: 'error' })
      return
    }

    setLoading(true)
    try {
      setStatus({ msg: 'Building tx...', type: 'normal' })
      const { tx, hash: txHash } = await buildPaymentTx(publicKey, recipient.trim(), amount, memo || undefined)

      setStatus({ msg: 'Confirm on device...', type: 'normal' })
      const signature = await sign(txHash, 'stellar')

      setStatus({ msg: 'Broadcasting...', type: 'normal' })
      const hash = await submitTx(tx, publicKey, signature)

      setStatus({ msg: `Sent! ${hash.slice(0, 12)}...`, type: 'success' })
      setRecipient('')
      setAmount('')
      setMemo('')

      setTimeout(() => {
        getBalance(publicKey).then(b => setBalance(b + ' XLM'))
      }, 3000)
    } catch (e: any) {
      setStatus({ msg: e.message || 'Failed', type: 'error' })
    }
    setLoading(false)
  }

  return (
    <div className="w-screen h-screen relative">
      <div className="absolute inset-0 z-0">
        <FaultyTerminal
          scale={1.5}
          gridMul={[2, 1]}
          digitSize={1.2}
          timeScale={0.5}
          scanlineIntensity={0.5}
          glitchAmount={1}
          flickerAmount={1}
          noiseAmp={1}
          chromaticAberration={0}
          dither={0}
          curvature={0.1}
          tint="#fed925"
          mouseReact
          mouseStrength={0.5}
          pageLoadAnimation
          brightness={0.6}
        />
      </div>

      <div className="absolute inset-0 z-10 flex items-center justify-center p-4">
        <div className="w-full max-w-md bg-black/80 border border-yellow-500/30 rounded-lg p-6 backdrop-blur-sm">
          <h1 className="text-xl font-mono text-yellow-400 mb-6 text-center">
            MULTICHAIN WALLET
          </h1>

          {!serialSupported && (
            <div className="text-red-500 text-sm mb-4 text-center">
              Web Serial not supported. Use Chrome or Edge.
            </div>
          )}

          <div className="mb-6">
            <button
              onClick={handleConnect}
              disabled={!serialSupported || loading}
              className="w-full py-3 bg-yellow-500/20 border border-yellow-500/50 text-yellow-400 font-mono rounded hover:bg-yellow-500/30 disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {connected ? 'DISCONNECT' : 'CONNECT WALLET'}
            </button>
          </div>

          {connected && (
            <>
              <div className="mb-6 p-4 bg-black/50 rounded border border-yellow-500/20">
                <div className="flex justify-between mb-2">
                  <span className="text-yellow-500/60 text-sm">Address</span>
                  <span className="text-yellow-400 font-mono text-sm">{shortAddr(publicKey)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-yellow-500/60 text-sm">Balance</span>
                  <span className="text-yellow-400 font-mono">{balance}</span>
                </div>
              </div>

              <div className="space-y-4 mb-6">
                <div>
                  <label className="text-yellow-500/60 text-sm block mb-1">Recipient</label>
                  <input
                    type="text"
                    value={recipient}
                    onChange={e => setRecipient(e.target.value)}
                    placeholder="GABC...XYZ"
                    className="w-full p-3 rounded font-mono text-sm"
                  />
                </div>
                <div>
                  <label className="text-yellow-500/60 text-sm block mb-1">Amount (XLM)</label>
                  <input
                    type="text"
                    value={amount}
                    onChange={e => setAmount(e.target.value)}
                    placeholder="0.00"
                    className="w-full p-3 rounded font-mono text-sm"
                  />
                </div>
                <div>
                  <label className="text-yellow-500/60 text-sm block mb-1">Memo (optional)</label>
                  <input
                    type="text"
                    value={memo}
                    onChange={e => setMemo(e.target.value)}
                    placeholder="Optional"
                    className="w-full p-3 rounded font-mono text-sm"
                  />
                </div>
              </div>

              <button
                onClick={handleSend}
                disabled={loading}
                className="w-full py-3 bg-yellow-500 text-black font-mono font-bold rounded hover:bg-yellow-400 disabled:opacity-50 disabled:cursor-not-allowed"
              >
                {loading ? 'PROCESSING...' : 'SEND PAYMENT'}
              </button>
            </>
          )}

          <div className={`mt-4 text-center text-sm font-mono ${
            status.type === 'error' ? 'text-red-500' :
            status.type === 'success' ? 'text-green-500' : 'text-yellow-500/60'
          }`}>
            {status.msg}
          </div>
        </div>
      </div>
    </div>
  )
}
