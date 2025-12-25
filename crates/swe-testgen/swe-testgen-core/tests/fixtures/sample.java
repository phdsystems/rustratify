// Sample Java file for integration testing
package com.example.sample;

/**
 * Math utilities class.
 */
public class MathUtils {

    /**
     * Add two integers.
     */
    public static int add(int a, int b) {
        return a + b;
    }

    /**
     * Subtract b from a.
     */
    public static int subtract(int a, int b) {
        return a - b;
    }

    /**
     * Divide a by b.
     * @throws IllegalArgumentException if b is zero
     */
    public static double divide(double a, double b) {
        if (b == 0) {
            throw new IllegalArgumentException("Division by zero");
        }
        return a / b;
    }
}

/**
 * A simple calculator class.
 */
public class Calculator {
    private int value;

    public Calculator() {
        this.value = 0;
    }

    public Calculator(int initial) {
        this.value = initial;
    }

    public void add(int n) {
        this.value += n;
    }

    public void subtract(int n) {
        this.value -= n;
    }

    public int getValue() {
        return this.value;
    }

    public void reset() {
        this.value = 0;
    }
}
