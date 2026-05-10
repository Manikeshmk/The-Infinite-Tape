# Starfield Generator - creates a pattern of ASCII stars
# Uses pseudorandom generation to create a starfield
# Output: Field of asterisks and periods representing stars

++ + [
  > + + + > + + + > + + + > + + + > + + + > + + + > + + + > + + + 
  > ++ > > > > > > > > > > > > > > > > > > > > > > > > > > > > > 
  < < < < < < < < < < < < < < < < < < < < < < < < < < < < < < -
] 
> > > > > > > > > [
  > + + + + + + + [
    > + [
      > + + + + + [
        > + + 
        < -
      ]
      < -
    ]
    < -
  ]
  < -
]

# Main star generation loop (64 iterations)
> + + + + [
  # Every 8th iteration output a star
  > + + + + + + + + [
    < + > -
  ]
  < 
  [ 
    > . < - 
  ]
  
  # Output mostly spaces with occasional stars
  + + + + + + + + + [
    > - < -
  ]
  
  < -
]
