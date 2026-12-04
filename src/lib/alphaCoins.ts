import { supabase } from "./supabase";

export type AlphaCoinsWallet = {
  accountId: string;
  balance: number;
  updatedAt: string;
};

export type AlphaCoinsTransaction = {
  id: string;
  transactionType: string;
  amount: number;
  balanceAfter: number;
  referenceId: string;
  description: string;
  createdAt: string;
};

export type AlphaCoinsPaymentResult = {
  status: "success" | "already_processed" | "insufficient_funds";
  transaction_id?: string;
  account_id: string;
  item_id: string;
  amount: number;
  balance: number;
};

function safeInteger(value: unknown, label: string): number {
  const parsed = typeof value === "number" ? value : Number(value);
  if (!Number.isSafeInteger(parsed)) {
    throw new Error(`The AlphaCoins ${label} is outside the supported safe integer range.`);
  }
  return parsed;
}

export async function getMyAlphaCoinsWallet(): Promise<AlphaCoinsWallet | null> {
  const { data, error } = await supabase.rpc("get_my_alpha_coins_wallet");
  if (error) throw error;

  const row = Array.isArray(data) ? data[0] : data;
  if (!row) return null;

  return {
    accountId: String(row.account_id),
    balance: safeInteger(row.balance, "balance"),
    updatedAt: String(row.updated_at),
  };
}

export async function getMyAlphaCoinsTransactions(limit = 25): Promise<AlphaCoinsTransaction[]> {
  const boundedLimit = Math.max(1, Math.min(100, Math.trunc(limit)));
  const { data, error } = await supabase.rpc("get_my_alpha_coins_transactions", {
    p_limit: boundedLimit,
  });
  if (error) throw error;

  return (data ?? []).map((row: any) => ({
    id: String(row.id),
    transactionType: String(row.transaction_type),
    amount: safeInteger(row.amount, "transaction amount"),
    balanceAfter: safeInteger(row.balance_after, "transaction balance"),
    referenceId: String(row.reference_id ?? ""),
    description: String(row.description ?? ""),
    createdAt: String(row.created_at),
  }));
}

export async function spendAlphaCoins(args: {
  requestId: string;
  itemId: string;
  amount: number;
  description?: string;
}): Promise<AlphaCoinsPaymentResult> {
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(args.requestId)) {
    throw new Error("A valid stable payment request ID is required.");
  }
  if (!/^[a-zA-Z0-9._:-]{1,120}$/.test(args.itemId)) {
    throw new Error("Invalid Alpha Store item ID.");
  }
  if (!Number.isSafeInteger(args.amount) || args.amount <= 0) {
    throw new Error("AlphaCoins payment amount must be a positive safe integer.");
  }
  if ((args.description ?? "").trim().length > 200) {
    throw new Error("Payment description is too long.");
  }

  const { data, error } = await supabase.rpc("spend_alpha_coins", {
    p_request_id: args.requestId,
    p_item_id: args.itemId,
    p_amount: args.amount,
    p_description: (args.description ?? "").trim(),
  });
  if (error) throw error;

  const result = data as AlphaCoinsPaymentResult;
  if (!result || typeof result.status !== "string") {
    throw new Error("The AlphaCoins payment service returned an invalid response.");
  }
  return {
    ...result,
    amount: safeInteger(result.amount, "payment amount"),
    balance: safeInteger(result.balance, "payment balance"),
  };
}
