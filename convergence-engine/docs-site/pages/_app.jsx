export default function App({ Component, pageProps }) {
  return (
    <div style={{ maxWidth: "800px", margin: "0 auto", padding: "2em", fontFamily: "system-ui, sans-serif" }}>
      <nav style={{ marginBottom: "2em", borderBottom: "1px solid #eee", paddingBottom: "1em" }}>
        <a href="/" style={{ marginRight: "1em" }}>Home</a>
        <a href="/architecture" style={{ marginRight: "1em" }}>Architecture</a>
        <a href="/modules" style={{ marginRight: "1em" }}>Modules</a>
        <a href="/cpack" style={{ marginRight: "1em" }}>CPACK</a>
        <a href="/corpus" style={{ marginRight: "1em" }}>Corpus</a>
      </nav>
      <Component {...pageProps} />
    </div>
  );
}
