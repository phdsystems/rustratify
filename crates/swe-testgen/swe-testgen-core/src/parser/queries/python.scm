; Python function definitions
(function_definition
  name: (identifier) @function.name
  parameters: (parameters) @function.params
  return_type: (type)? @function.return_type
  body: (block) @function.body
) @function.definition

; Async function definitions
(function_definition
  "async" @function.async
  name: (identifier) @function.name
  parameters: (parameters) @function.params
  return_type: (type)? @function.return_type
) @function.definition

; Class definitions
(class_definition
  name: (identifier) @class.name
  body: (block) @class.body
) @class.definition

; Method definitions (functions inside classes)
(class_definition
  body: (block
    (function_definition
      name: (identifier) @method.name
      parameters: (parameters) @method.params
      return_type: (type)? @method.return_type
    ) @method.definition
  )
)

; Decorated functions
(decorated_definition
  (decorator)* @function.decorator
  definition: (function_definition
    name: (identifier) @function.name
  )
)

; Parameters with type hints
(typed_parameter
  (identifier) @param.name
  type: (type) @param.type
)

; Parameters with default values
(default_parameter
  name: (identifier) @param.name
  value: (_) @param.default
)
