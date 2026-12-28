const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const store = {
  get(k, d) { try { const v = JSON.parse(localStorage.getItem('tool:' + k)); return v === null || v === undefined ? d : v; } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem('tool:' + k, JSON.stringify(v)); } catch (e) {} }
};
const fmt = (n, d = 0) => Number(n || 0).toLocaleString('vi-VN', { maximumFractionDigits: d });
const vnd = (n) => fmt(Math.round(Number(n) || 0)) + '₫';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let __toastTimer;
function toast(msg) {
  const t = $('#toast'); if (!t) return;
  t.textContent = msg; t.classList.add('show');
  clearTimeout(__toastTimer); __toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}
function download(name, content, type = 'text/plain') {
  const b = content instanceof Blob ? content : new Blob([content], { type: type + ';charset=utf-8' });
  const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1500);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast('Đã copy!'); }
  catch (e) { toast('Không copy tự động được — hãy bôi đen và copy thủ công'); }
}

// ---------- logic của tool ----------
const meta = store.get('meta', {});
const today = new Date().toISOString().slice(0, 10);
if (!meta.date) meta.date = today;
['shop', 'shopinfo', 'customer', 'date', 'note'].forEach((id) => {
  if (meta[id] !== undefined) $('#' + id).value = meta[id];
  $('#' + id).addEventListener('input', () => { meta[id] = $('#' + id).value; store.set('meta', meta); renderInvoice(); });
});
let rows = store.get('rows', [{ name: 'Áo thun', qty: 2, price: 120000 }]);

function renderRows() {
  $('#rows').innerHTML = rows.map((r, i) =>
    '<div class="row" style="margin-bottom:8px;flex-wrap:nowrap">' +
    '<input placeholder="Tên hàng" value="' + esc(r.name) + '" data-i="' + i + '" data-k="name" style="flex:2">' +
    '<input type="number" min="0" value="' + r.qty + '" data-i="' + i + '" data-k="qty" style="flex:.55;min-width:60px">' +
    '<input type="number" min="0" value="' + r.price + '" data-i="' + i + '" data-k="price" style="flex:1;min-width:90px">' +
    '<button class="btn sm danger" data-del="' + i + '" title="Xóa dòng">✕</button></div>'
  ).join('');
}
function renderInvoice() {
  const m = meta;
  const total = rows.reduce((s, r) => s + (Number(r.qty) || 0) * (Number(r.price) || 0), 0);
  $('#invoice').innerHTML =
    '<div class="inv"><h2>HÓA ĐƠN BÁN HÀNG</h2>' +
    '<div class="spread"><div><b>' + esc(m.shop || 'Cửa hàng') + '</b><div class="muted">' + esc(m.shopinfo || '') + '</div></div><div class="muted">Ngày: ' + esc(m.date || '') + '</div></div>' +
    '<p><b>Khách hàng:</b> ' + esc(m.customer || 'Khách lẻ') + '</p>' +
    '<table><thead><tr><th>#</th><th>Mặt hàng</th><th>SL</th><th>Đơn giá</th><th>Thành tiền</th></tr></thead><tbody>' +
    rows.map((r, i) => '<tr><td>' + (i + 1) + '</td><td>' + esc(r.name) + '</td><td>' + (Number(r.qty) || 0) + '</td><td>' + vnd(r.price) + '</td><td>' + vnd((Number(r.qty) || 0) * (Number(r.price) || 0)) + '</td></tr>').join('') +
    '</tbody></table>' +
    '<div class="spread" style="margin-top:12px;font-size:20px"><b>TỔNG CỘNG</b><b>' + vnd(total) + '</b></div>' +
    (m.note ? '<p class="muted" style="text-align:center">' + esc(m.note) + '</p>' : '') + '</div>';
}
$('#rows').addEventListener('input', (e) => {
  const t = e.target;
  if (!t.dataset.k) return;
  rows[Number(t.dataset.i)][t.dataset.k] = t.dataset.k === 'name' ? t.value : Number(t.value) || 0;
  store.set('rows', rows);
  renderInvoice();
});
$('#rows').addEventListener('click', (e) => {
  const b = e.target.closest('[data-del]');
  if (!b) return;
  rows.splice(Number(b.dataset.del), 1);
  store.set('rows', rows);
  renderRows(); renderInvoice();
});
$('#btn-add').addEventListener('click', () => {
  rows.push({ name: '', qty: 1, price: 0 });
  store.set('rows', rows);
  renderRows(); renderInvoice();
  const inputs = $$('#rows [data-k="name"]');
  if (inputs.length) inputs[inputs.length - 1].focus();
});
$('#btn-print').addEventListener('click', () => window.print());
$('#btn-csv').addEventListener('click', () => {
  const lines = ['Ten hang,So luong,Don gia,Thanh tien'];
  rows.forEach((r) => lines.push('"' + String(r.name).replace(/"/g, '""') + '",' + (Number(r.qty) || 0) + ',' + (Number(r.price) || 0) + ',' + ((Number(r.qty) || 0) * (Number(r.price) || 0))));
  download('hoa-don-' + (meta.date || 'hom-nay') + '.csv', String.fromCharCode(65279) + lines.join(String.fromCharCode(10)), 'text/csv');
});
renderRows(); renderInvoice();
