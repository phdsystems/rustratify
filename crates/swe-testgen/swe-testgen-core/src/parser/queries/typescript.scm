; TypeScript/JavaScript function declarations
(function_declaration
  name: (identifier) @function.name
  parameters: (formal_parameters) @function.params
  return_type: (type_annotation)? @function.return_type
) @function.definition

; Arrow functions assigned to variables/constants
(lexical_declaration
  (variable_declarator
    name: (identifier) @function.name
    value: (arrow_function
      parameters: (formal_parameters) @function.params
      return_type: (type_annotation)? @function.return_type
    ) @function.definition
  )
)

; Method definitions in classes
(method_definition
  name: (property_identifier) @method.name
  parameters: (formal_parameters) @method.params
  return_type: (type_annotation)? @method.return_type
) @method.definition

; Class declarations
(class_declaration
  name: (type_identifier) @class.name
  body: (class_body) @class.body
) @class.definition

; Export declarations
(export_statement) @export

; Async functions
(function_declaration
  "async" @function.async
)

(arrow_function
  "async" @function.async
)

; Method signatures
(method_signature
  name: (property_identifier) @method.name
  parameters: (formal_parameters) @method.params
  return_type: (type_annotation)? @method.return_type
)
