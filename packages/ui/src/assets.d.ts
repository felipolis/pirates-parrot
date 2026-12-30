/** Vite's way of importing the address of an image. */
declare module '*.webp?url' {
  const url: string;
  export default url;
}
