import pylib

def run():
    result = pylib.sum_rs(10, 30)
    print('Sum of 10 and 30 is ', result)

def greetings():
    greeting_text = pylib.greetings_rs("Jitendra")
    print(greeting_text)