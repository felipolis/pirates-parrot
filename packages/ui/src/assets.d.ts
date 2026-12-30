/** Vite's way of importing the address of a file. */
declare module '*.webp?url' {
  const url: string;
  export default url;
}

declare module '*.woff2?url' {
  const url: string;
  export default url;
}
