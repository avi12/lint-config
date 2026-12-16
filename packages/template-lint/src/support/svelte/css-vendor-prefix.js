const VENDOR_PREFIX = /^-\w+-/u;

/** A property's vendor prefix (`-webkit-`), or an empty string */
export function getVendorPrefix(property) {
  return VENDOR_PREFIX.exec(property)?.[0] || "";
}

/** Whether a property carries a vendor prefix */
export function hasVendorPrefix(property) {
  return Boolean(getVendorPrefix(property));
}

/** A property without its vendor prefix */
export function stripVendorPrefix(property) {
  return property.slice(getVendorPrefix(property).length);
}
