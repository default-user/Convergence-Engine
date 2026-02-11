export function useMDXComponents(components) {
  return {
    h1: ({ children }) => <h1 style={{ fontSize: "2em", marginBottom: "0.5em" }}>{children}</h1>,
    h2: ({ children }) => <h2 style={{ fontSize: "1.5em", marginBottom: "0.4em" }}>{children}</h2>,
    h3: ({ children }) => <h3 style={{ fontSize: "1.2em", marginBottom: "0.3em" }}>{children}</h3>,
    p: ({ children }) => <p style={{ lineHeight: "1.6", marginBottom: "1em" }}>{children}</p>,
    code: ({ children }) => (
      <code style={{ background: "#f4f4f4", padding: "0.2em 0.4em", borderRadius: "3px", fontSize: "0.9em" }}>
        {children}
      </code>
    ),
    ...components,
  };
}
