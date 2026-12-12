import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { supabase } from "./lib/supabase";
import {
  getMyAlphaCoinsTransactions,
  getMyAlphaCoinsWallet,
  type AlphaCoinsTransaction,
  type AlphaCoinsWallet as AlphaCoinsWalletData,
} from "./lib/alphaCoins";
import "./AlphaCoinsWallet.css";

function errorMessage(error: unknown): string {
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return "Could not load the AlphaCoins wallet.";
}

function formatCoins(value: number): string {
  return new Intl.NumberFormat(undefined, { maximumFractionDigits: 0 }).format(value);
}

function formatSignedAmount(value: number): string {
  const sign = value > 0 ? "+" : "";
  return `${sign}${formatCoins(value)}`;
}

export default function AlphaCoinsWallet() {
  const [accountId, setAccountId] = useState<string | null>(null);
  const [wallet, setWallet] = useState<AlphaCoinsWalletData | null>(null);
  const [transactions, setTransactions] = useState<AlphaCoinsTransaction[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [refreshVersion, setRefreshVersion] = useState(0);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | null = null;
    void listen("alpha-coins-wallet-updated", () => setRefreshVersion((value) => value + 1))
      .then((stopListening) => { if (disposed) stopListening(); else unlisten = stopListening; })
      .catch((listenError) => console.warn("Could not listen for AlphaCoins wallet updates:", listenError));
    return () => { disposed = true; unlisten?.(); };
  }, []);

  useEffect(() => {
    let cancelled = false;
    let requestSequence = 0;

    const loadWallet = async (userId: string | null) => {
      const sequence = ++requestSequence;
      if (!userId) {
        setAccountId(null);
        setWallet(null);
        setTransactions([]);
        setError("");
        setLoading(false);
        return;
      }

      setAccountId(userId);
      setLoading(true);
      setError("");
      try {
        const [nextWallet, nextTransactions] = await Promise.all([
          getMyAlphaCoinsWallet(),
          getMyAlphaCoinsTransactions(4),
        ]);
        if (cancelled || sequence !== requestSequence) return;
        if (nextWallet && nextWallet.accountId !== userId) {
          throw new Error("The active Alpha Account changed while the wallet was loading.");
        }
        setWallet(nextWallet);
        setTransactions(nextTransactions);
      } catch (loadError) {
        if (!cancelled && sequence === requestSequence) {
          setError(errorMessage(loadError));
          setWallet(null);
          setTransactions([]);
        }
      } finally {
        if (!cancelled && sequence === requestSequence) setLoading(false);
      }
    };

    void supabase.auth.getSession()
      .then(({ data, error: sessionError }) => {
        if (sessionError) throw sessionError;
        return loadWallet(data.session?.user.id ?? null);
      })
      .catch((sessionError: unknown) => {
        if (!cancelled) {
          setError(errorMessage(sessionError));
          setLoading(false);
        }
      });

    const { data: { subscription } } = supabase.auth.onAuthStateChange((_event, session) => {
      window.setTimeout(() => {
        if (!cancelled) void loadWallet(session?.user.id ?? null);
      }, 0);
    });

    return () => {
      cancelled = true;
      subscription.unsubscribe();
    };
  }, [refreshVersion]);

  return (
    <section className="alpha-coins-wallet" aria-label="AlphaCoins wallet">
      <div className="alpha-coins-wallet__identity">
        <span className="alpha-coins-wallet__eyebrow">ALPHA ACCOUNT WALLET</span>
        <strong>AlphaCoins</strong>
        <span className="alpha-coins-wallet__subtext">
          Shared balance across Alpha Launcher and AlphaClient
        </span>
      </div>

      <div className="alpha-coins-wallet__balance-block">
        <span className="alpha-coins-wallet__balance-label">AVAILABLE BALANCE</span>
        <strong className="alpha-coins-wallet__balance">
          {loading && wallet === null ? "…" : wallet ? formatCoins(wallet.balance) : "—"}
          <span>AC</span>
        </strong>
      </div>

      <button
        type="button"
        className="alpha-coins-wallet__refresh"
        onClick={() => setRefreshVersion((value) => value + 1)}
        disabled={!accountId || loading}
      >
        {loading ? "Loading…" : "Refresh"}
      </button>

      {!accountId && !loading && (
        <p className="alpha-coins-wallet__message">Sign in to your Alpha Account to view your wallet.</p>
      )}
      {error && <p className="alpha-coins-wallet__message alpha-coins-wallet__message--error">{error}</p>}

      {accountId && !loading && !error && (
        <div className="alpha-coins-wallet__history">
          <span className="alpha-coins-wallet__history-title">RECENT ACTIVITY</span>
          {transactions.length === 0 ? (
            <span className="alpha-coins-wallet__empty">No transactions yet.</span>
          ) : (
            transactions.map((transaction) => (
              <div className="alpha-coins-wallet__transaction" key={transaction.id}>
                <span className="alpha-coins-wallet__transaction-copy">
                  <strong>{transaction.description || transaction.referenceId || transaction.transactionType}</strong>
                  <small>{new Date(transaction.createdAt).toLocaleString()}</small>
                </span>
                <strong className={transaction.amount > 0 ? "is-credit" : "is-debit"}>
                  {formatSignedAmount(transaction.amount)}
                </strong>
              </div>
            ))
          )}
        </div>
      )}
    </section>
  );
}
