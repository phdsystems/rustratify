package calculator

import (
	"errors"
	"fmt"
)

// Calculator provides basic arithmetic operations
type Calculator struct {
	memory float64
}

// NewCalculator creates a new Calculator instance
func NewCalculator() *Calculator {
	return &Calculator{memory: 0}
}

// Add adds two numbers and returns the result
func Add(a, b int) int {
	return a + b
}

// Subtract subtracts b from a
func Subtract(a, b int) int {
	return a - b
}

// Multiply multiplies two integers
func Multiply(a, b int) int {
	return a * b
}

// Divide divides a by b and returns the result and an error
func Divide(a, b float64) (float64, error) {
	if b == 0 {
		return 0, errors.New("division by zero")
	}
	return a / b, nil
}

// Sum calculates the sum of a variadic number of integers
func Sum(nums ...int) int {
	total := 0
	for _, num := range nums {
		total += num
	}
	return total
}

// Store stores a value in the calculator's memory
func (c *Calculator) Store(value float64) {
	c.memory = value
}

// Recall retrieves the value from the calculator's memory
func (c Calculator) Recall() float64 {
	return c.memory
}

// Clear resets the calculator's memory to zero
func (c *Calculator) Clear() {
	c.memory = 0
}

// AddToMemory adds a value to the calculator's memory
func (c *Calculator) AddToMemory(value float64) {
	c.memory += value
}

// privateHelper is a private helper function
func privateHelper(x int) int {
	return x * 2
}

// Format formats a number as a string
func Format(num float64, precision int) string {
	return fmt.Sprintf("%.*f", precision, num)
}
