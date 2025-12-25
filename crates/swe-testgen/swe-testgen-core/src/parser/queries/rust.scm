; Rust function definitions
(function_item
  name: (identifier) @function.name
  parameters: (parameters) @function.params
  return_type: (type_identifier)? @function.return_type
  body: (block) @function.body
) @function.definition

; Async functions
(function_item
  "async" @function.async
  name: (identifier) @function.name
)

; Public functions
(function_item
  visibility_modifier: (visibility_modifier)? @function.visibility
  name: (identifier) @function.name
)

; Impl blocks (methods)
(impl_item
  type: (type_identifier) @impl.type
  body: (declaration_list
    (function_item
      name: (identifier) @method.name
      parameters: (parameters) @method.params
      return_type: (_)? @method.return_type
    ) @method.definition
  )
) @impl.block

; Trait implementations
(impl_item
  trait: (type_identifier)? @impl.trait
  type: (type_identifier) @impl.type
)

; Struct definitions
(struct_item
  name: (type_identifier) @struct.name
) @struct.definition

; Function parameters
(parameter
  pattern: (identifier) @param.name
  type: (_) @param.type
)

; Self parameters
(self_parameter) @param.self

; Mutable parameters
(parameter
  "mut" @param.mut
)

; Generic parameters
(type_parameters
  (type_parameter
    (type_identifier) @generic.param
  )
)

; Where clauses
(where_clause) @where.clause
