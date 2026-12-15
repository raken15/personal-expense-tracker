import { useCallback, useEffect, useMemo, useState, type FormEvent } from 'react'
import { Auth0Provider, useAuth0 } from '@auth0/auth0-react'

type Category = { id: string; name: string }
type Transaction = {
  id: string; kind: 'income' | 'expense'; amount: string; currency: string
  occurred_at: string; category_id: string | null; category_name: string | null; description: string | null
}
type TransactionPage = { items: Transaction[]; next_cursor: string | null; total_count: number }
type CurrencyTotal = { currency: string; income: string; expenses: string; net: string }
type Section = 'overview' | 'transactions' | 'categories'
type Draft = { kind: 'expense' | 'income'; amount: string; currency: string; occurred_at: string; category_id: string; description: string }

const API_URL = (import.meta.env.VITE_API_URL || 'http://127.0.0.1:3000').replace(/\/$/, '')
const TRANSACTION_PAGE_SIZE = 20
const REAUTH_MESSAGE = 'Your sign-in session needs attention. Sign in again to continue.'
const formatLocalDateTime = (date: Date) => {
  const local = new Date(date.getTime() - date.getTimezoneOffset() * 60_000)
  return local.toISOString().slice(0, 16)
}
const formatLocalDate = (date: Date) => formatLocalDateTime(date).slice(0, 10)
const initialDraft = (): Draft => ({ kind: 'expense', amount: '', currency: 'USD', occurred_at: formatLocalDateTime(new Date()), category_id: '', description: '' })
const INITIAL_DATE = new Date()
const INITIAL_MONTH = `${INITIAL_DATE.getFullYear()}-${String(INITIAL_DATE.getMonth() + 1).padStart(2, '0')}-01`
const INITIAL_DAY = formatLocalDate(INITIAL_DATE)

function ConfigurationNotice() {
  return <main className="setup-page"><div className="setup-card"><span className="eyebrow">PERSONAL FINANCE, MADE CLEAR</span><h1>Connect your sign in</h1><p>Add your Auth0 application settings to <code>frontend/.env.local</code>, then restart Vite.</p><pre>VITE_AUTH0_DOMAIN=your-tenant.region.auth0.com<br/>VITE_AUTH0_CLIENT_ID=your-spa-client-id<br/>VITE_AUTH0_AUDIENCE=https://personal-expense-tracker-api<br/>VITE_API_URL=http://127.0.0.1:3000</pre><p>Allow your Vite origin in Auth0 and keep the same exact origin in the API's <code>API_ALLOWED_ORIGINS</code>.</p></div></main>
}

export function RootApp() {
  const domain = import.meta.env.VITE_AUTH0_DOMAIN as string | undefined
  const clientId = import.meta.env.VITE_AUTH0_CLIENT_ID as string | undefined
  const audience = import.meta.env.VITE_AUTH0_AUDIENCE as string | undefined
  if (!domain || !clientId || !audience) return <ConfigurationNotice />
  return <AuthApplication domain={domain} clientId={clientId} audience={audience} />
}

function AuthApplication({ domain, clientId, audience }: { domain: string; clientId: string; audience: string }) {
  const redirectUri = window.location.origin
  return <AuthProvider domain={domain} clientId={clientId} audience={audience} redirectUri={redirectUri} />
}

function AuthProvider({ domain, clientId, audience, redirectUri }: { domain: string; clientId: string; audience: string; redirectUri: string }) {
  return <Auth0Provider domain={domain} clientId={clientId} authorizationParams={{ redirect_uri: redirectUri, audience }} cacheLocation="memory">
    <Dashboard audience={audience} />
  </Auth0Provider>
}

function Dashboard({ audience }: { audience: string }) {
  const { isLoading, isAuthenticated, error, user, loginWithRedirect, logout, getAccessTokenSilently } = useAuth0()
  const [section, setSection] = useState<Section>('overview')
  const [categories, setCategories] = useState<Category[]>([])
  const [transactions, setTransactions] = useState<Transaction[]>([])
  const [nextCursor, setNextCursor] = useState<string | null>(null)
  const [totalTransactionCount, setTotalTransactionCount] = useState(0)
  const [cursorHistory, setCursorHistory] = useState<(string | null)[]>([null])
  const [totals, setTotals] = useState<CurrencyTotal[]>([])
  const [from, setFrom] = useState(INITIAL_MONTH)
  const [to, setTo] = useState(INITIAL_DAY)
  const [categoryName, setCategoryName] = useState('')
  const [editingCategory, setEditingCategory] = useState<string | null>(null)
  const [draft, setDraft] = useState<Draft>(initialDraft)
  const [editingTransaction, setEditingTransaction] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [notice, setNotice] = useState('')

  const api = useCallback(async <T,>(path: string, init: RequestInit = {}): Promise<T> => {
    let token: string | undefined
    try {
      token = await getAccessTokenSilently({ authorizationParams: { audience } })
    } catch (cause) {
      if (isInteractionRequired(cause)) throw new Error(REAUTH_MESSAGE)
      throw cause
    }
    if (!token) throw new Error(REAUTH_MESSAGE)
    const response = await fetch(`${API_URL}/api/v1${path}`, {
      ...init,
      headers: { Authorization: `Bearer ${token}`, ...(init.body ? { 'Content-Type': 'application/json' } : {}), ...init.headers },
    })
    if (!response.ok) {
      if (response.status === 401) throw new Error(REAUTH_MESSAGE)
      const problem = await response.json().catch(() => null) as { detail?: string; title?: string } | null
      throw new Error(problem?.detail || problem?.title || `Request failed (${response.status})`)
    }
    if (response.status === 204) return undefined as T
    return response.json() as Promise<T>
  }, [audience, getAccessTokenSilently])

  const loadCategories = useCallback(async () => setCategories(await api<Category[]>('/categories')), [api])
  const loadTransactions = useCallback(async (cursor: string | null = null) => {
    const params = new URLSearchParams({ limit: String(TRANSACTION_PAGE_SIZE) })
    if (cursor) params.set('cursor', cursor)
    const page = await api<TransactionPage>(`/transactions?${params}`)
    setTransactions(page.items); setNextCursor(page.next_cursor); setTotalTransactionCount(page.total_count)
  }, [api])
  const loadTotals = useCallback(async () => {
    const params = new URLSearchParams({ from, to })
    try { setTotals(await api<CurrencyTotal[]>(`/reports/summary?${params}`)) }
    catch (cause) { setNotice(cause instanceof Error ? cause.message : 'Could not load summary.') }
  }, [api, from, to])
  const refresh = useCallback(async (history: (string | null)[] = cursorHistory) => {
    setBusy(true); setNotice('')
    try { await Promise.all([loadCategories(), loadTransactions(history.at(-1) ?? null), loadTotals()]) }
    catch (cause) { setNotice(cause instanceof Error ? cause.message : 'Could not load your data.') }
    finally { setBusy(false) }
  }, [cursorHistory, loadCategories, loadTransactions, loadTotals])

  useEffect(() => { if (isAuthenticated) void Promise.resolve().then(() => refresh()) }, [isAuthenticated, refresh])

  const recentTransactions = useMemo(() => transactions.slice(0, 5), [transactions])
  const transactionRangeStart = (cursorHistory.length - 1) * TRANSACTION_PAGE_SIZE + 1
  const transactionRangeEnd = Math.min(transactionRangeStart + transactions.length - 1, totalTransactionCount)
  const transactionRangeLabel = totalTransactionCount === 0
    ? 'No transactions'
    : transactions.length === 0
      ? `No transactions on this page · ${totalTransactionCount} total`
      : `Showing ${transactionRangeStart}–${transactionRangeEnd} of ${totalTransactionCount} transaction${totalTransactionCount === 1 ? '' : 's'}`

  async function submitCategory(event: FormEvent) {
    event.preventDefault(); setBusy(true); setNotice('')
    try {
      await api(editingCategory ? `/categories/${editingCategory}` : '/categories', { method: editingCategory ? 'PATCH' : 'POST', body: JSON.stringify({ name: categoryName }) })
      setCategoryName(''); setEditingCategory(null); await loadCategories()
    } catch (cause) { setNotice(cause instanceof Error ? cause.message : 'Could not save category.') }
    finally { setBusy(false) }
  }
  async function removeCategory(id: string) {
    if (!window.confirm('Delete this category? Existing transaction snapshots will remain.')) return
    try { await api(`/categories/${id}`, { method: 'DELETE' }); await loadCategories() }
    catch (cause) { setNotice(cause instanceof Error ? cause.message : 'Could not delete category.') }
  }
  async function submitTransaction(event: FormEvent) {
    event.preventDefault(); setBusy(true); setNotice('')
    const payload = { ...draft, category_id: draft.category_id || null, occurred_at: new Date(draft.occurred_at).toISOString() }
    try {
      await api(editingTransaction ? `/transactions/${editingTransaction}` : '/transactions', { method: editingTransaction ? 'PATCH' : 'POST', body: JSON.stringify(payload) })
      setDraft(initialDraft()); setEditingTransaction(null); setCursorHistory([null]); await loadTransactions(null); await loadTotals()
    } catch (cause) { setNotice(cause instanceof Error ? cause.message : 'Could not save transaction.') }
    finally { setBusy(false) }
  }
  async function removeTransaction(id: string) {
    if (!window.confirm('Delete this transaction?')) return
    const moveBack = cursorHistory.length > 1 && transactions.length === 1
    const history = moveBack ? cursorHistory.slice(0, -1) : cursorHistory
    try {
      await api(`/transactions/${id}`, { method: 'DELETE' })
      if (moveBack) setCursorHistory(history)
      await refresh(history)
    }
    catch (cause) { setNotice(cause instanceof Error ? cause.message : 'Could not delete transaction.') }
  }
  function editTransaction(item: Transaction) {
    setEditingTransaction(item.id)
    setDraft({ kind: item.kind, amount: item.amount, currency: item.currency, occurred_at: formatLocalDateTime(new Date(item.occurred_at)), category_id: item.category_id ?? '', description: item.description ?? '' })
    setSection('transactions')
    window.scrollTo({ top: 0, behavior: 'smooth' })
  }

  if (isLoading) return <main className="center-state"><span className="spinner" />Checking your session…</main>
  if (error) return <main className="center-state"><h1>Sign in could not finish</h1><p>{error.message}</p><button onClick={() => loginWithRedirect()}>Try again</button></main>
  if (!isAuthenticated) return <main className="welcome"><div className="welcome-copy"><span className="eyebrow">A CALMER WAY TO TRACK YOUR MONEY</span><h1>Know where your<br /><em>money goes.</em></h1><p>One simple place for the spending, income, and small choices that add up.</p><button className="primary" onClick={() => loginWithRedirect()}>Sign in to your account <span>→</span></button><small>Private to you. Your financial data stays yours.</small></div><div className="welcome-art"><div className="orbit orbit-one" /><div className="orbit orbit-two" /><div className="coin coin-a">↗</div><div className="coin coin-b">−</div><div className="mini-card"><span>THIS MONTH</span><strong>$2,840<span>.50</span></strong><div className="sparkline">⌁⌁⌁⌁⌁⌁</div><small>Looking good so far</small></div><div className="float-dot" /></div></main>

  return <div className="app-shell">
    <aside className="sidebar">
      <a className="brand" href="#overview" onClick={() => setSection('overview')}>
        <span className="brand-name">Personal Expense<br />Tracker<small>YOUR MONEY, IN FOCUS</small></span>
      </a>
      <div className="side-label">WORKSPACE</div>
      <nav>{(['overview', 'transactions', 'categories'] as Section[]).map(item => <button key={item} className={section === item ? 'nav-item active' : 'nav-item'} onClick={() => setSection(item)}><span className="nav-icon">{item === 'overview' ? '◫' : item === 'transactions' ? '↕' : '◈'}</span>{item[0].toUpperCase() + item.slice(1)}</button>)}</nav>
      <div className="sidebar-bottom">
        <div className="privacy-note"><span>✳</span><p><b>Your data is yours.</b><br />Private and secure by design.</p></div>
        <button className="profile" onClick={() => logout({ logoutParams: { returnTo: window.location.origin } })}><span className="avatar">{user?.name?.[0]?.toUpperCase() ?? 'Y'}</span><span className="profile-name">{user?.name ?? user?.email ?? 'My account'}<small>Sign out</small></span><span className="more">⋯</span></button>
      </div>
    </aside>
    <main className="main-content"><header className="topbar"><div><span className="breadcrumb">Personal finance</span><span className="crumb-sep">/</span><b>{section}</b></div><div className="top-actions"><span className="status-dot" />Private workspace <span className="top-divider" /><span className="today">{INITIAL_DATE.toLocaleDateString(undefined, { weekday: 'short', month: 'short', day: 'numeric' })}</span></div></header>
      <section className="page-content"><div className="page-heading"><div><span className="eyebrow">YOUR FINANCIAL SNAPSHOT</span><h1>{section === 'overview' ? 'Good to see you.' : section === 'transactions' ? 'Transactions' : 'Your categories'}</h1><p>{section === 'overview' ? 'Here’s how things are looking.' : section === 'transactions' ? 'Every little detail, all in one place.' : 'Organize spending the way that makes sense to you.'}</p></div>{section === 'overview' && <button className="primary small-primary" onClick={() => { setEditingTransaction(null); setDraft(initialDraft()); setSection('transactions') }}>＋ New transaction</button>}</div>
        {notice && <div className="notice" role="alert"><span>!</span>{notice}{notice === REAUTH_MESSAGE && <button className="reauth-button" onClick={() => void loginWithRedirect()}>Sign in again</button>}<button className="dismiss-button" onClick={() => setNotice('')} aria-label="Dismiss">×</button></div>}
        {busy && <div className="loading-line">Updating your workspace…</div>}
        {section === 'overview' && <>
          <div className="range-control"><span>SUMMARY PERIOD</span><label>From <input type="date" value={from} onChange={e => setFrom(e.target.value)} /></label><label>To <input type="date" value={to} onChange={e => setTo(e.target.value)} /></label><button onClick={() => void loadTotals()}>Update</button></div>
          <div className="summary-grid">
            {totals.length ? totals.map(total => <article className="summary-card" key={total.currency}>
              <div className="card-top"><span className="currency-code">{total.currency}</span><span className="card-menu">•••</span></div>
              <div className="metric-label">Net balance</div>
              <strong className={total.net.startsWith('-') ? 'metric negative' : 'metric'}>{total.currency} {total.net}</strong>
              <div className="metric-foot"><span className="income-text">↗ {total.income}</span><span className="expense-text">↘ {total.expenses}</span></div>
              <div className="card-accent" />
            </article>) : <div className="empty-card"><span>◌</span><b>No activity in this date range</b><p>Create a transaction to see your currency totals here.</p></div>}
            <button className="add-card" onClick={() => { setDraft(initialDraft()); setSection('transactions') }}><span>＋</span><b>Add a transaction</b><small>Capture a little detail</small></button>
          </div>
          <div className="section-row"><div><h2>Recent activity</h2><p>Your latest money moves</p></div><button className="text-button" onClick={() => setSection('transactions')}>See all transactions <span>→</span></button></div>
          <div className="table-card"><TransactionTable items={recentTransactions} onEdit={editTransaction} onDelete={removeTransaction} empty="No transactions yet. Add one to get started." /></div>
        </>}
        {section === 'categories' && <div className="content-columns"><section className="panel"><div className="panel-heading"><div><h2>{editingCategory ? 'Rename category' : 'Add a category'}</h2><p>Names are private to your account.</p></div><span className="panel-icon">◈</span></div><form className="stack-form" onSubmit={submitCategory}><label>Category name<input required maxLength={80} value={categoryName} onChange={e => setCategoryName(e.target.value)} placeholder="e.g. Groceries" /></label><div className="form-actions"><button type="submit" className="primary" disabled={busy}>{editingCategory ? 'Save changes' : 'Add category'}</button>{editingCategory && <button type="button" className="quiet-button" onClick={() => { setEditingCategory(null); setCategoryName('') }}>Cancel</button>}</div></form></section><section className="panel list-panel"><div className="panel-heading"><div><h2>All categories <span className="count">{categories.length}</span></h2><p>Used to organize your transactions.</p></div></div>{categories.length ? <ul className="category-list">{categories.map((category, index) => <li key={category.id}><span className={`category-dot dot-${index % 5}`} /><b>{category.name}</b><div className="row-actions"><button onClick={() => { setEditingCategory(category.id); setCategoryName(category.name) }}>Edit</button><button className="danger-link" onClick={() => void removeCategory(category.id)}>Delete</button></div></li>)}</ul> : <div className="inline-empty">No categories yet. Add one to make transactions easier to browse.</div>}</section></div>}
        {section === 'transactions' && <><section className="panel transaction-form-panel"><div className="panel-heading"><div><h2>{editingTransaction ? 'Edit transaction' : 'Add a transaction'}</h2><p>Amounts stay exact from entry through storage.</p></div><span className="panel-icon">↕</span></div><form className="transaction-form" onSubmit={submitTransaction}><label>Type<select value={draft.kind} onChange={e => setDraft({ ...draft, kind: e.target.value as Draft['kind'] })}><option value="expense">Expense</option><option value="income">Income</option></select></label><label>Amount<input required inputMode="decimal" pattern="[0-9]+(\.[0-9]+)?" value={draft.amount} onChange={e => setDraft({ ...draft, amount: e.target.value })} placeholder="0.00" /></label><label>Currency<input required maxLength={3} minLength={3} pattern="[A-Za-z]{3}" value={draft.currency} onChange={e => setDraft({ ...draft, currency: e.target.value.toUpperCase() })} /></label><label>Date and time<input required type="datetime-local" value={draft.occurred_at} onChange={e => setDraft({ ...draft, occurred_at: e.target.value })} /></label><label>Category<select value={draft.category_id} onChange={e => setDraft({ ...draft, category_id: e.target.value })}><option value="">No category</option>{categories.map(c => <option key={c.id} value={c.id}>{c.name}</option>)}</select></label><label className="description-field">Description <span className="optional">Optional</span><input maxLength={500} value={draft.description} onChange={e => setDraft({ ...draft, description: e.target.value })} placeholder="What was it for?" /></label><div className="form-actions full-row"><button className="primary" disabled={busy}>{editingTransaction ? 'Save transaction' : 'Add transaction'}</button>{editingTransaction && <button type="button" className="quiet-button" onClick={() => { setEditingTransaction(null); setDraft(initialDraft()) }}>Cancel edit</button>}</div></form></section><div className="section-row transaction-list-heading"><div><h2>All transactions</h2><p>{transactionRangeLabel}</p></div><div className="pagination"><button disabled={!nextCursor} onClick={() => { if (!nextCursor) return; const history = [...cursorHistory, nextCursor]; setCursorHistory(history); void loadTransactions(nextCursor) }}>← Older</button><button disabled={cursorHistory.length <= 1} onClick={() => { const history = cursorHistory.slice(0, -1); setCursorHistory(history); void loadTransactions(history.at(-1) ?? null) }}>Newer →</button></div></div><div className="table-card"><TransactionTable items={transactions} onEdit={editTransaction} onDelete={removeTransaction} empty="No transactions yet. Add one above." /></div></>}
      </section>
    </main>
  </div>
}

function isInteractionRequired(cause: unknown): boolean {
  if (!cause || typeof cause !== 'object' || !('error' in cause)) return false
  const authError = String((cause as { error: unknown }).error)
  return ['login_required', 'consent_required', 'interaction_required'].includes(authError)
}

function TransactionTable({ items, onEdit, onDelete, empty }: { items: Transaction[]; onEdit: (item: Transaction) => void; onDelete: (id: string) => void; empty: string }) {
  if (!items.length) return <div className="table-empty"><span>↗</span><b>{empty}</b></div>
  return <div className="table-scroll"><table><thead><tr><th>TRANSACTION</th><th>CATEGORY</th><th>DATE</th><th>AMOUNT</th><th /></tr></thead><tbody>{items.map(item => <tr key={item.id}><td><span className={`transaction-icon ${item.kind}`}>{item.kind === 'income' ? '↙' : '↗'}</span><span className="transaction-title">{item.description || (item.kind === 'income' ? 'Income' : 'Expense')}<small>{item.kind === 'income' ? 'Income' : 'Expense'}</small></span></td><td>{item.category_name ? <span className="category-chip"><i />{item.category_name}</span> : <span className="muted">—</span>}</td><td className="date-cell">{new Date(item.occurred_at).toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' })}</td><td className={item.kind === 'income' ? 'amount income-text' : 'amount'}>{item.kind === 'income' ? '+' : '−'} {item.currency} {item.amount}</td><td><div className="row-actions"><button onClick={() => onEdit(item)}>Edit</button><button className="danger-link" onClick={() => onDelete(item.id)}>Delete</button></div></td></tr>)}</tbody></table></div>
}
