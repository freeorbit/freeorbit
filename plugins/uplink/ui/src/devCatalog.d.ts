/** True only in `pnpm dev`, the developer build with Add to shipped catalog
 * (GM-41, D-GM-136). An everyday bundle drops every branch it guards. */
declare const __DEV_CATALOG__: boolean;
