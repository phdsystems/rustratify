// Sample Go file for integration testing
package sample

import "errors"

// Add returns the sum of two integers.
func Add(a, b int) int {
	return a + b
}

// Subtract returns a minus b.
func Subtract(a, b int) int {
	return a - b
}

// Divide returns a divided by b, with error handling for division by zero.
func Divide(a, b float64) (float64, error) {
	if b == 0 {
		return 0, errors.New("division by zero")
	}
	return a / b, nil
}

// Sum returns the sum of all provided numbers.
func Sum(nums ...int) int {
	total := 0
	for _, n := range nums {
		total += n
	}
	return total
}

// Calculator is a simple calculator struct.
type Calculator struct {
	value int
}

// NewCalculator creates a new Calculator with an initial value.
func NewCalculator(initial int) *Calculator {
	return &Calculator{value: initial}
}

// Add adds n to the current value.
func (c *Calculator) Add(n int) {
	c.value += n
}

// Subtract subtracts n from the current value.
func (c *Calculator) Subtract(n int) {
	c.value -= n
}

// GetValue returns the current value.
func (c *Calculator) GetValue() int {
	return c.value
}

// Reset resets the value to zero.
func (c *Calculator) Reset() {
	c.value = 0
}
