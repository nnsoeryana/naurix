import { useEffect, useState } from "react";
import { usageApi, type Price, type Prices } from "./api";

const field = "rounded border border-line bg-transparent px-2 py-1 text-xs";
const COLUMNS = [["input", "Input"], ["output", "Output"], ["cacheRead", "Cache read"], ["cacheWrite", "Cache write"]] as const;
const EMPTY: Price = { model: "", input: 0, output: 0, cacheRead: 0, cacheWrite: 0 };

/** The price table behind estimated cost. Saved as a whole, validated by the backend. */
export function PriceSettings() {
  const [prices, setPrices] = useState<Prices | null>(null);
  const [message, setMessage] = useState("");
  useEffect(() => {
    usageApi.prices().then(setPrices, (e) => setMessage(String(e)));
  }, []);
  if (!prices) return <p className="text-xs text-danger">{message}</p>;
  const edit = (i: number, patch: Partial<Price>) => (setMessage(""), setPrices({ ...prices, list: prices.list.map((p, j) => (j === i ? { ...p, ...patch } : p)) }));
  const save = () => usageApi.savePrices({ ...prices, asOf: new Date().toISOString().slice(0, 10) }).then((p) => (setPrices(p), setMessage("Saved")), (e) => setMessage(String(e)));

  return (
    <div className="border-b border-line py-3">
      <h2 className="text-sm font-medium">Model prices for estimated cost</h2>
      <p className="mb-2 text-xs text-muted">USD per million tokens, as of {prices.asOf}. An estimate, not your bill or subscription. A model not listed shows “Not reported”.</p>
      <table className="text-xs">
        <thead className="text-faint"><tr><th className="text-left font-medium">Model</th>{COLUMNS.map(([k, n]) => <th key={k} className="text-left font-medium">{n}</th>)}</tr></thead>
        <tbody>
          {prices.list.map((p, i) => (
            <tr key={i}>
              <td><input aria-label="Model" className={`${field} w-56 font-mono`} value={p.model} onChange={(e) => edit(i, { model: e.target.value })} /></td>
              {COLUMNS.map(([k, n]) => <td key={k}><input aria-label={`${p.model} ${n}`} type="number" min={0} step="any" className={`${field} w-24`} value={p[k]} onChange={(e) => edit(i, { [k]: Number(e.target.value) })} /></td>)}
              <td><button className="px-2 text-faint hover:text-cloud" aria-label={`Remove ${p.model}`} onClick={() => setPrices({ ...prices, list: prices.list.filter((_, j) => j !== i) })}>×</button></td>
            </tr>
          ))}
        </tbody>
      </table>
      <div className="mt-2 flex items-center gap-2">
        <button className={`${field} hover:bg-raised`} onClick={() => setPrices({ ...prices, list: [...prices.list, EMPTY] })}>Add model</button>
        <button className={`${field} hover:bg-raised`} onClick={() => void save()}>Save prices</button>
        <span className="text-xs text-muted" role="status">{message}</span>
      </div>
    </div>
  );
}
