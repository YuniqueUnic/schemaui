// Defaults for nodes constructed in the browser, matching an unannotated Rust node.
export const nodeDefaults = {
  title: null,
  description: null,
  default_value: null,
  visible_when: null,
  control: null,
  bounds: null,
  content: null,
} as const;

export const fieldDefaults = {
  type: "field",
  enum_options: null,
  enum_values: null,
  enum_details: null,
  nullable: false,
  multiline: false,
} as const;
