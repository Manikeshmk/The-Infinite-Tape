# Procedural Terrain Generator
# Uses mathematical patterns to create terrain variations
# Output: ASCII terrain with height variations

# Initialize base values
+ + + + + + + + + + [
  > + + + + + > + + + + + > + + + + + > + + + + + > + + + + +
  < < < < -
]

# Terrain generation loop (40 iterations)
> > > > > + + + + + + + + [
  
  # Height variation
  > + + [
    > . < -
  ]
  
  # Valley marker
  > + + + + + [
    > - > + < < -
  ]
  > [
    > . . . < -
  ]
  
  # Mountain peak
  < + + + [
    > + > + < < -
  ]
  > [
    > . < -
  ]
  
  # Reset for next iteration
  < < -
]
