; Java method declarations
(method_declaration
  (modifiers)? @method.modifiers
  type: (_) @method.return_type
  name: (identifier) @method.name
  parameters: (formal_parameters) @method.params
  body: (block)? @method.body
) @method.definition

; Java constructor declarations
(constructor_declaration
  (modifiers)? @constructor.modifiers
  name: (identifier) @constructor.name
  parameters: (formal_parameters) @constructor.params
  body: (constructor_body) @constructor.body
) @constructor.definition

; Java class declarations
(class_declaration
  (modifiers)? @class.modifiers
  name: (identifier) @class.name
  body: (class_body) @class.body
) @class.definition

; Java interface declarations
(interface_declaration
  (modifiers)? @interface.modifiers
  name: (identifier) @interface.name
  body: (interface_body) @interface.body
) @interface.definition

; Java enum declarations
(enum_declaration
  (modifiers)? @enum.modifiers
  name: (identifier) @enum.name
  body: (enum_body) @enum.body
) @enum.definition

; Method parameters
(formal_parameter
  type: (_) @param.type
  name: (identifier) @param.name
)

; Spread parameters (varargs)
(spread_parameter
  type: (_) @param.type
  name: (identifier) @param.name
)

; Annotations
(marker_annotation
  name: (identifier) @annotation.name
) @annotation

(annotation
  name: (identifier) @annotation.name
  arguments: (annotation_argument_list)? @annotation.args
) @annotation

; Modifiers
(modifiers
  [
    "public"
    "private"
    "protected"
    "static"
    "final"
    "abstract"
    "synchronized"
    "native"
    "strictfp"
    "transient"
    "volatile"
  ] @modifier
)

; Interface method declarations (no body)
(method_declaration
  (modifiers)? @interface_method.modifiers
  type: (_) @interface_method.return_type
  name: (identifier) @interface_method.name
  parameters: (formal_parameters) @interface_method.params
) @interface_method.definition

; Field declarations
(field_declaration
  (modifiers)? @field.modifiers
  type: (_) @field.type
  declarator: (variable_declarator
    name: (identifier) @field.name
    value: (_)? @field.value
  )
) @field.definition

; Static initializers
(static_initializer
  body: (block) @static_init.body
) @static_init

; Instance initializers
(block) @instance_init
