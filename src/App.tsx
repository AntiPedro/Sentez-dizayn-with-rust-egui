export default function App() {
  return (
    <main className="flex min-h-screen items-center justify-center bg-white p-8 text-neutral-900">
      <div className="max-w-xl space-y-4">
        <h1 className="text-3xl font-semibold tracking-tight">Sentez — Rust + egui</h1>
        <p className="text-neutral-600">
          Sentez arayüzü saf Rust ve egui ile yeniden yazıldı. Bu sandbox sayfası yalnızca durum bilgisidir; asıl uygulama
          HTML/WebView içermeyen yerel bir masaüstü programıdır.
        </p>
        <ul className="list-disc space-y-1 pl-5 text-sm text-neutral-600">
          <li>
            Kaynak: <code className="rounded bg-neutral-100 px-1.5 py-0.5">sentez-rs/</code> klasörü
          </li>
          <li>
            GitHub dalı: <code className="rounded bg-neutral-100 px-1.5 py-0.5">AntiPedro/Sentez-site → rust-egui</code>
          </li>
          <li>
            Çalıştırma: <code className="rounded bg-neutral-100 px-1.5 py-0.5">cargo run --release</code>
          </li>
        </ul>
      </div>
    </main>
  );
}
